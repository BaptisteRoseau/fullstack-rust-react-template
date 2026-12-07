use super::*;
use chrono::{TimeZone, Utc};

fn user() -> User {
    User {
        id: Uuid::new_v4(),
        username: "ada".to_string(),
        first_name: "Ada".to_string(),
        last_name: "Lovelace".to_string(),
        email: "ada@example.com".to_string(),
        permissions: vec![rbac::Permissions::UploadFile],
        created_at: Utc.timestamp_millis_opt(1_000).unwrap(),
        updated_at: Utc.timestamp_millis_opt(2_000).unwrap(),
    }
}

#[test]
fn test_get_me_response_copies_the_stored_profile() {
    let user = user();
    let id = user.id;

    let response = GetMeResponse::from(user);

    assert_eq!(response.id, id, "id {} must be {id}", response.id);
    assert_eq!(
        response.username, "ada",
        "username is {}",
        response.username
    );
    assert_eq!(
        response.permissions,
        vec!["UploadFile".to_string()],
        "permissions are {:?}",
        response.permissions
    );
    assert_eq!(
        (response.created_at, response.updated_at),
        (1_000, 2_000),
        "timestamps must be in milliseconds, got {} and {}",
        response.created_at,
        response.updated_at
    );
}
