use laravel::time::Timestamp;
use serde::Serialize;

use crate::models::{Role, User};

#[derive(Serialize)]
pub struct UserResource {
    pub id: i64,
    pub login: String,
    pub email: String,
    pub role: Role,
    pub created_at: Timestamp,
}

impl From<&User> for UserResource {
    fn from(user: &User) -> Self {
        Self {
            id: user.id,
            login: user.login.clone(),
            email: user.email.clone(),
            role: user.role,
            created_at: user.created_at,
        }
    }
}
