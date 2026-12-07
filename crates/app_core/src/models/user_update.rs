use uuid::Uuid;

/// The fields of a user to change. A `None` field is left as it is.
#[derive(Debug, Clone, Default)]
pub struct UserUpdate {
    pub id: Uuid,
    pub username: Option<String>,
    pub first_name: Option<String>,
    pub last_name: Option<String>,
    pub email: Option<String>,
}

impl From<UserUpdate> for database::models::UserPatch {
    fn from(update: UserUpdate) -> Self {
        Self {
            id: update.id,
            username: update.username,
            first_name: update.first_name,
            last_name: update.last_name,
            email: update.email,
            permissions: None,
        }
    }
}
