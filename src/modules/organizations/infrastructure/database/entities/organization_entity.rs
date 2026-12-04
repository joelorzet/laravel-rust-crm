use laravel::model::{BelongsToMany, HasMany, model};
use laravel::str::Uuid;
use laravel::time::Timestamp;

use crate::modules::customers::infrastructure::database::entities::customer_entity::CustomerEntity;
use crate::modules::orders::infrastructure::database::entities::order_entity::OrderEntity;
use crate::modules::organizations::infrastructure::database::entities::organization_member_entity::OrganizationMemberEntity;
use crate::modules::products::infrastructure::database::entities::product_entity::ProductEntity;
use crate::modules::projects::infrastructure::database::entities::project_entity::ProjectEntity;
use crate::modules::users::infrastructure::database::entities::user_entity::UserEntity;

#[model(table = "organizations")]
pub struct OrganizationEntity {
    pub id: Uuid,
    pub name: String,
    pub slug: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to_many(foreign_join_key = "organization_id", related_join_key = "user_id")]
    pub members: BelongsToMany<UserEntity, OrganizationMemberEntity>,
    #[has_many(foreign_key = "organization_id")]
    pub customers: HasMany<CustomerEntity>,
    #[has_many(foreign_key = "organization_id")]
    pub products: HasMany<ProductEntity>,
    #[has_many(foreign_key = "organization_id")]
    pub orders: HasMany<OrderEntity>,
    #[has_many(foreign_key = "organization_id")]
    pub projects: HasMany<ProjectEntity>,
}
