use std::sync::Arc;

use app_core::error::AppCoreError;
use app_core::models::UserUpdate;
use database::Database;
use database::testing::MockDatabase;
use tokio::sync::RwLock;
use uuid::Uuid;

/// The mock, to inspect afterwards, and the same database as `app_core` takes it.
fn databases() -> (Arc<RwLock<MockDatabase>>, Arc<RwLock<dyn Database>>) {
    let mock = Arc::new(RwLock::new(MockDatabase::default()));
    let db: Arc<RwLock<dyn Database>> = mock.clone();
    (mock, db)
}

async fn registered_user(db: &Arc<RwLock<dyn Database>>) -> Uuid {
    let id = Uuid::new_v4();
    app_core::user::register(
        db,
        id,
        "jdoe".to_string(),
        "John".to_string(),
        "Doe".to_string(),
        "jdoe@example.com".to_string(),
    )
    .await
    .expect("registering a user in the mock database");
    id
}

#[tokio::test]
async fn test_get_user_reads_the_stored_row() {
    let (_, db) = databases();
    let id = registered_user(&db).await;

    let user = app_core::user::get_user(&db, id).await;

    assert!(
        matches!(user, Ok(ref user) if user.id == id && user.username == "jdoe"),
        "the stored user {id} must be read back, got {user:?}"
    );
}

#[tokio::test]
async fn test_get_user_answers_not_found_for_a_missing_user() {
    let (mock, db) = databases();
    let missing = Uuid::new_v4();

    let user = app_core::user::get_user(&db, missing).await;

    assert!(
        matches!(user, Err(AppCoreError::NotFound(_))),
        "a missing user must answer NotFound, got {user:?}"
    );
    let count = mock.read().await.users.len();
    assert_eq!(count, 0, "reading must not create a user, found {count}");
}

#[tokio::test]
async fn test_update_user_changes_the_patched_fields() {
    let (mock, db) = databases();
    let id = registered_user(&db).await;
    let update = UserUpdate {
        id,
        first_name: Some("Jane".to_string()),
        ..UserUpdate::default()
    };

    let user = app_core::user::update_user(&db, update).await;

    assert!(
        matches!(user, Ok(ref user) if user.first_name == "Jane" && user.last_name == "Doe"),
        "only the first name must change, got {user:?}"
    );
    let first_name = mock.read().await.users[&id].first_name.clone();
    assert_eq!(first_name, "Jane", "the stored first name is {first_name}");
}

#[tokio::test]
async fn test_update_user_answers_not_found_for_a_missing_user() {
    let (mock, db) = databases();
    let missing = Uuid::new_v4();
    let update = UserUpdate {
        id: missing,
        first_name: Some("Jane".to_string()),
        ..UserUpdate::default()
    };

    let user = app_core::user::update_user(&db, update).await;

    assert!(
        matches!(user, Err(AppCoreError::NotFound(_))),
        "a missing user must answer NotFound, got {user:?}"
    );
    let count = mock.read().await.users.len();
    assert_eq!(count, 0, "updating must not create a user, found {count}");
}

#[tokio::test]
async fn test_delete_user_removes_the_row() {
    let (mock, db) = databases();
    let id = registered_user(&db).await;

    let result = app_core::user::delete_user(&db, id).await;

    assert!(
        result.is_ok(),
        "deleting user {id} must succeed, got {result:?}"
    );
    let still_there = mock.read().await.users.contains_key(&id);
    assert!(!still_there, "user {id} is still stored after the delete");
}

#[tokio::test]
async fn test_delete_user_answers_not_found_for_a_missing_user() {
    let (_, db) = databases();
    let missing = Uuid::new_v4();

    let result = app_core::user::delete_user(&db, missing).await;

    assert!(
        matches!(result, Err(AppCoreError::NotFound(_))),
        "a missing user must answer NotFound, got {result:?}"
    );
}
