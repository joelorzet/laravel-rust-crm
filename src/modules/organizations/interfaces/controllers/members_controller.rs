use laravel::inertia::{self, props};
use laravel::prelude::*;
use laravel::validation::invalid;
use serde::Deserialize;

use crate::common::domain::role::Role;
use crate::common::interfaces::filters::domain_error_filter::{invalid_on, rejection};
use crate::modules::organizations::application::mappers::member_mapper::MemberMapper;
use crate::modules::organizations::application::services::members_service::MembersService;
use crate::modules::organizations::interfaces::controllers::dtos::add_member_dto::AddMemberDto;
use crate::modules::organizations::interfaces::controllers::dtos::change_member_role_dto::ChangeMemberRoleDto;
use crate::modules::organizations::interfaces::extractors::current_member::CurrentMember;

#[derive(Deserialize)]
pub struct MemberParams {
    member: u64,
}

pub async fn index(current: CurrentMember, members: Inject<MembersService>) -> laravel::Result<inertia::Page> {
    let members = members.find_many(&current.actor).await.map_err(rejection)?;

    Ok(inertia::render(
        "Members/Index",
        props! {
            members => members
                .iter()
                .map(|member| MemberMapper::to_response_dto(member, current.actor.user_id))
                .collect::<Vec<_>>(),
            roles => Role::ALL.map(Role::as_str),
        },
    ))
}

pub async fn store(
    current: CurrentMember,
    members: Inject<MembersService>,
    Valid(dto): Valid<AddMemberDto>,
) -> laravel::Result<Redirect> {
    let Ok(role) = dto.role.parse::<Role>() else {
        invalid!(role => "Choose a valid role.");
    };

    let member = members
        .add(&current.actor, &dto.email, role)
        .await
        .map_err(invalid_on("email"))?;

    inertia::flash("toast", format!("{} joined as {}.", member.name, member.role))?;

    Ok(Redirect::to(format!("/orgs/{}/members", current.slug())))
}

pub async fn update(
    current: CurrentMember,
    members: Inject<MembersService>,
    Params(params): Params<MemberParams>,
    Valid(dto): Valid<ChangeMemberRoleDto>,
) -> laravel::Result<Redirect> {
    let Ok(role) = dto.role.parse::<Role>() else {
        invalid!(role => "Choose a valid role.");
    };

    let member = members
        .change_role(&current.actor, params.member, role)
        .await
        .map_err(invalid_on("role"))?;

    inertia::flash("toast", format!("{} is now {}.", member.name, member.role))?;

    Ok(Redirect::to(format!("/orgs/{}/members", current.slug())))
}

pub async fn destroy(
    current: CurrentMember,
    members: Inject<MembersService>,
    Params(params): Params<MemberParams>,
) -> laravel::Result<Redirect> {
    members
        .remove(&current.actor, params.member)
        .await
        .map_err(invalid_on("member"))?;

    inertia::flash("toast", "Member removed.")?;

    Ok(Redirect::to(format!("/orgs/{}/members", current.slug())))
}
