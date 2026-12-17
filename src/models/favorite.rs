use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;

use crate::models::{User, Wine};

#[model]
pub struct Favorite {
    pub id: i64,
    pub user_id: i64,
    pub wine_id: i64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
    #[belongs_to]
    pub wine: BelongsTo<Wine>,
}
