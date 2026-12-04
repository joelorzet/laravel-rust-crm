use crate::common::application::errors::service_error::Failure;
use crate::modules::organizations::domain::member::Member;
use crate::modules::organizations::infrastructure::database::entities::organization_member_entity::OrganizationMemberEntity;
use crate::modules::organizations::interfaces::controllers::dtos::member_response_dto::MemberResponseDto;
use crate::modules::users::infrastructure::database::entities::user_entity::UserEntity;

pub struct MemberMapper;

impl MemberMapper {
    pub fn to_member(user: &UserEntity, membership: &OrganizationMemberEntity) -> Result<Member, Failure> {
        Ok(Member {
            user_id: user.id,
            name: user.name.clone(),
            email: user.email.clone(),
            role: membership.role.parse()?,
            joined_at: membership.created_at,
        })
    }

    pub fn to_response_dto(member: &Member, viewer_id: u64) -> MemberResponseDto {
        MemberResponseDto {
            user_id: member.user_id,
            name: member.name.clone(),
            email: member.email.clone(),
            role: member.role.as_str(),
            joined_at: member.joined_at,
            is_you: member.user_id == viewer_id,
        }
    }
}
