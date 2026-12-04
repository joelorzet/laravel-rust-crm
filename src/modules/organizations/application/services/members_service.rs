use std::sync::Arc;

use crate::common::application::errors::service_error::ServiceError;
use crate::common::domain::actor::Actor;
use crate::common::domain::permission::Permission;
use crate::common::domain::role::Role;
use crate::modules::organizations::application::repositories::member_repository::MemberRepository;
use crate::modules::organizations::domain::errors::organization_error::OrganizationError;
use crate::modules::organizations::domain::member::Member;
use crate::modules::organizations::domain::rules::membership_rule::ensure_can_manage;
use crate::modules::users::application::repositories::user_repository::UserRepository;

pub struct MembersService {
    members: Arc<dyn MemberRepository>,
    users: Arc<dyn UserRepository>,
}

impl MembersService {
    pub fn new(members: Arc<dyn MemberRepository>, users: Arc<dyn UserRepository>) -> Self {
        Self { members, users }
    }

    pub async fn find_many(&self, actor: &Actor) -> Result<Vec<Member>, ServiceError> {
        actor.authorize(Permission::ViewWorkspace)?;

        Ok(self.members.find_many(actor.organization_id).await?)
    }

    /// Adds someone who already has an account, by their email.
    pub async fn add(&self, actor: &Actor, email: &str, role: Role) -> Result<Member, ServiceError> {
        actor.authorize(Permission::ManageMembers)?;
        ensure_can_manage(actor.role, role)?;

        let user = self
            .users
            .find_by_email(email)
            .await?
            .ok_or_else(|| OrganizationError::EmailNotRegistered(email.to_owned()))?;

        if self.members.find(actor.organization_id, user.id).await?.is_some() {
            return Err(OrganizationError::AlreadyMember(user.email).into());
        }

        self.members.add(actor.organization_id, user.id, role).await?;

        Ok(self
            .members
            .find(actor.organization_id, user.id)
            .await?
            .ok_or(OrganizationError::NotAMember)?)
    }

    pub async fn change_role(&self, actor: &Actor, user_id: u64, role: Role) -> Result<Member, ServiceError> {
        let member = self.managed_member(actor, user_id).await?;
        ensure_can_manage(actor.role, role)?;

        if member.role == role {
            return Ok(member);
        }

        self.ensure_an_owner_remains(actor, &member).await?;
        self.members.update_role(actor.organization_id, user_id, role).await?;

        Ok(Member { role, ..member })
    }

    pub async fn remove(&self, actor: &Actor, user_id: u64) -> Result<(), ServiceError> {
        let member = self.managed_member(actor, user_id).await?;

        self.ensure_an_owner_remains(actor, &member).await?;

        Ok(self.members.remove(actor.organization_id, user_id).await?)
    }

    /// The member `actor` wants to change, once it's clear they may change them at all.
    async fn managed_member(&self, actor: &Actor, user_id: u64) -> Result<Member, ServiceError> {
        actor.authorize(Permission::ManageMembers)?;

        if user_id == actor.user_id {
            return Err(OrganizationError::OwnMembership.into());
        }

        let member = self
            .members
            .find(actor.organization_id, user_id)
            .await?
            .ok_or(OrganizationError::NotAMember)?;

        ensure_can_manage(actor.role, member.role)?;

        Ok(member)
    }

    async fn ensure_an_owner_remains(&self, actor: &Actor, member: &Member) -> Result<(), ServiceError> {
        if member.role == Role::Owner && self.members.count_with_role(actor.organization_id, Role::Owner).await? <= 1 {
            return Err(OrganizationError::LastOwner.into());
        }

        Ok(())
    }
}
