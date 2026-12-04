use async_trait::async_trait;

use crate::common::application::errors::service_error::Failure;
use crate::modules::users::domain::user::User;

#[async_trait]
pub trait UserRepository: Send + Sync {
    async fn find_by_email(&self, email: &str) -> Result<Option<User>, Failure>;
}
