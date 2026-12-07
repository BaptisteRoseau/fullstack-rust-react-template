use uuid::Uuid;

/// The fields of a user to create. A new user starts with no permission.
#[derive(Debug, Clone)]
pub struct NewUser {
    pub id: Uuid,
    pub username: String,
    pub first_name: String,
    pub last_name: String,
    pub email: String,
}

impl From<NewUser> for database::models::UserPatch {
    fn from(user: NewUser) -> Self {
        Self {
            id: user.id,
            username: Some(user.username),
            first_name: Some(user.first_name),
            last_name: Some(user.last_name),
            email: Some(user.email),
            permissions: Some(serde_json::Value::Array(Vec::new())),
        }
    }
}
