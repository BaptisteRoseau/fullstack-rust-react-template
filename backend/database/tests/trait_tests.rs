use database::{DatabasePool, error::DatabaseError, models::UserPatch};
use test_trait::{test_trait, test_trait_suite};
use uuid::Uuid;

/// Integration tests for the database traits, run against every backend.
///
/// When adding a test here:
/// - mark it `#[test_trait]` and take the subject as `&impl DatabasePool`; the
///   function name becomes the test name, and that is the only place it is written
/// - run a read method inside `read()`, and end every transaction yourself
/// - helpers are regular functions, left alone by the macro
#[test_trait_suite]
pub mod suite {
    use super::*;

    #[test_trait]
    async fn commit_persists_the_writes(db: &impl DatabasePool) {
        let id = Uuid::new_v4();
        let tx = db.write().await.expect("opening a write transaction");
        register(&*tx, id).await;
        tx.commit().await.expect("commit failed");

        let found = read_user_exists(db, id).await;
        assert!(found, "user {id} must be stored after commit");
    }

    #[test_trait]
    async fn rollback_discards_the_writes(db: &impl DatabasePool) {
        let id = Uuid::new_v4();
        let tx = db.write().await.expect("opening a write transaction");
        register(&*tx, id).await;
        tx.rollback().await.expect("rollback failed");

        let found = read_user_exists(db, id).await;
        assert!(!found, "user {id} must not be stored after rollback");
    }

    #[test_trait]
    async fn drop_discards_the_writes(db: &impl DatabasePool) {
        let id = Uuid::new_v4();
        {
            let tx = db.write().await.expect("opening a write transaction");
            register(&*tx, id).await;
            drop(tx);
        }

        let found = read_user_exists(db, id).await;
        assert!(!found, "user {id} must not be stored after a drop");
    }

    #[test_trait]
    async fn concurrent_writes_stay_isolated(db: &impl DatabasePool) {
        let first_id = Uuid::new_v4();
        let second_id = Uuid::new_v4();
        let first = db.write().await.expect("opening the first transaction");
        let second = db.write().await.expect("opening the second transaction");

        register(&*first, first_id).await;
        register(&*second, second_id).await;

        let seen_by_second = second.read_user(first_id).await;
        assert!(
            matches!(seen_by_second, Err(ref e) if matches!(**e, DatabaseError::NotFound(_))),
            "the second transaction must not see the first one's uncommitted user, got {seen_by_second:?}"
        );
        let seen_by_first = first.read_user(second_id).await;
        assert!(
            matches!(seen_by_first, Err(ref e) if matches!(**e, DatabaseError::NotFound(_))),
            "the first transaction must not see the second one's uncommitted user, got {seen_by_first:?}"
        );

        first.commit().await.expect("first commit failed");
        second.rollback().await.expect("second rollback failed");

        let first_stored = read_user_exists(db, first_id).await;
        let second_stored = read_user_exists(db, second_id).await;
        assert!(
            first_stored && !second_stored,
            "expected only the committed user, got first={first_stored} second={second_stored}"
        );
    }

    #[test_trait]
    async fn read_user(db: &impl DatabasePool) {
        let id = create_test_user(db).await;

        let tx = db.read().await.expect("opening a read transaction");
        let user = tx.read_user(id).await.expect("read_user failed");
        tx.commit().await.expect("commit failed");

        assert_eq!(user.id, id, "id mismatch: got {}", user.id);
    }

    #[test_trait]
    async fn read_user_unknown(db: &impl DatabasePool) {
        let tx = db.read().await.expect("opening a read transaction");
        let result = tx.read_user(Uuid::new_v4()).await;
        tx.commit().await.expect("commit failed");

        assert!(
            matches!(result, Err(ref e) if matches!(**e, DatabaseError::NotFound(_))),
            "an unknown user must answer NotFound, got {result:?}"
        );
    }

    #[test_trait]
    async fn create_api_key(db: &impl DatabasePool) {
        let owner = create_test_user(db).await;
        let perms = serde_json::json!(["UploadFile"]);
        let hash = format!("createhash-{}", Uuid::new_v4());
        let tx = db.write().await.expect("opening a write transaction");
        let key = tx
            .create_api_key(owner, "my-key".into(), hash.clone(), perms)
            .await
            .expect("create_api_key failed");
        tx.commit().await.expect("commit failed");

        assert_eq!(key.owner, owner, "owner mismatch: got {}", key.owner);
        assert_eq!(key.name, "my-key", "name mismatch: got {}", key.name);
        assert_eq!(key.hash, hash, "hash mismatch: got {}", key.hash);
    }

    #[test_trait]
    async fn create_api_key_hash_collision(db: &impl DatabasePool) {
        let owner = create_test_user(db).await;
        let hash = format!("collision-{}", Uuid::new_v4());
        create_owned_api_key_with_hash(db, owner, &hash).await;

        let tx = db.write().await.expect("opening a write transaction");
        let result = tx
            .create_api_key(owner, "again".into(), hash, serde_json::json!([]))
            .await;
        tx.rollback().await.expect("rollback failed");

        assert!(
            matches!(result, Err(ref e) if e.is_hash_collision()),
            "a second key with the same hash must answer HashCollision, got {result:?}"
        );
    }

    #[test_trait]
    async fn read_api_key_by_id(db: &impl DatabasePool) {
        let owner = create_test_user(db).await;
        let id = create_owned_api_key(db, owner, "by-id").await;

        let tx = db.read().await.expect("opening a read transaction");
        let found = tx
            .read_api_key_by_id(id)
            .await
            .expect("read_api_key_by_id failed");
        tx.commit().await.expect("commit failed");

        assert_eq!(found.id, id, "id mismatch: got {}", found.id);
        assert_eq!(found.owner, owner, "owner mismatch: got {}", found.owner);
    }

    #[test_trait]
    async fn read_api_key_by_hash(db: &impl DatabasePool) {
        let owner = create_test_user(db).await;
        let hash = format!("readhash-{}", Uuid::new_v4());
        create_owned_api_key_with_hash(db, owner, &hash).await;

        let tx = db.read().await.expect("opening a read transaction");
        let found = tx
            .read_api_key_by_hash(&hash)
            .await
            .expect("read_api_key_by_hash failed");
        tx.commit().await.expect("commit failed");

        assert_eq!(found.hash, hash, "hash mismatch: got {}", found.hash);
        assert_eq!(found.owner, owner, "owner mismatch: got {}", found.owner);
    }

    #[test_trait]
    async fn read_api_keys_by_owner(db: &impl DatabasePool) {
        let owner = create_test_user(db).await;
        let stranger = create_test_user(db).await;
        let older = create_owned_api_key(db, owner, "older").await;
        let newer = create_owned_api_key(db, owner, "newer").await;
        create_owned_api_key(db, stranger, "stranger").await;

        let tx = db.read().await.expect("opening a read transaction");
        let keys = tx
            .read_api_keys_by_owner(owner)
            .await
            .expect("read_api_keys_by_owner failed");
        tx.commit().await.expect("commit failed");

        let ids: Vec<Uuid> = keys.iter().map(|key| key.id).collect();
        assert_eq!(
            ids,
            vec![newer, older],
            "expected the owner's keys newest first, got {ids:?}"
        );
    }

    #[test_trait]
    async fn read_api_keys_by_owner_without_any(db: &impl DatabasePool) {
        let owner = create_test_user(db).await;

        let tx = db.read().await.expect("opening a read transaction");
        let keys = tx
            .read_api_keys_by_owner(owner)
            .await
            .expect("read_api_keys_by_owner failed");
        tx.commit().await.expect("commit failed");

        assert!(
            keys.is_empty(),
            "an owner with no key must list nothing, got {} key(s)",
            keys.len()
        );
    }

    #[test_trait]
    async fn update_user(db: &impl DatabasePool) {
        let id = create_test_user(db).await;

        let tx = db.write().await.expect("opening a write transaction");
        let updated = tx
            .update_user(UserPatch {
                first_name: Some("Ada".into()),
                last_name: Some("Lovelace".into()),
                ..empty_patch(id)
            })
            .await
            .expect("update_user failed");
        tx.commit().await.expect("commit failed");

        assert_eq!(
            updated.first_name, "Ada",
            "first_name mismatch: got {}",
            updated.first_name
        );
        assert_eq!(
            updated.last_name, "Lovelace",
            "last_name mismatch: got {}",
            updated.last_name
        );

        let tx = db.read().await.expect("opening a read transaction");
        let stored = tx.read_user(id).await.expect("read_user failed");
        tx.commit().await.expect("commit failed");
        assert_eq!(
            stored.first_name, "Ada",
            "the update was not persisted, read back {}",
            stored.first_name
        );
    }

    #[test_trait]
    async fn update_user_unknown(db: &impl DatabasePool) {
        let id = Uuid::new_v4();

        let tx = db.write().await.expect("opening a write transaction");
        let result = tx
            .update_user(UserPatch {
                first_name: Some("Ada".into()),
                ..empty_patch(id)
            })
            .await;
        tx.rollback().await.expect("rollback failed");

        match result {
            Err(e) if matches!(*e, DatabaseError::NotFound(_)) => {}
            Err(e) => panic!("updating an unknown user must answer NotFound, got {e:?}"),
            Ok(user) => panic!("updating an unknown user returned {}", user.id),
        }
    }

    #[test_trait]
    async fn register_keeps_the_local_name(db: &impl DatabasePool) {
        let id = Uuid::new_v4();
        let username = format!("testuser-{id}");
        let email = format!("{username}@example.com");
        let tx = db.write().await.expect("opening a write transaction");
        tx.register(id, username.clone(), "Ada".into(), "Lovelace".into(), email)
            .await
            .expect("first register failed");
        tx.commit().await.expect("commit failed");

        let new_email = format!("{username}@example.org");
        let tx = db.write().await.expect("opening a write transaction");
        let synced = tx
            .register(
                id,
                username,
                "Renamed".into(),
                "Upstream".into(),
                new_email.clone(),
            )
            .await
            .expect("second register failed");
        tx.commit().await.expect("commit failed");

        assert_eq!(
            synced.first_name, "Ada",
            "the provider must not overwrite a locally owned first_name, got {}",
            synced.first_name
        );
        assert_eq!(
            synced.last_name, "Lovelace",
            "the provider must not overwrite a locally owned last_name, got {}",
            synced.last_name
        );
        assert_eq!(
            synced.email, new_email,
            "email must be re-synced from the provider, got {}",
            synced.email
        );
    }

    #[test_trait]
    async fn delete_api_key(db: &impl DatabasePool) {
        let owner = create_test_user(db).await;
        let hash = format!("delhash-{}", Uuid::new_v4());
        let id = create_owned_api_key_with_hash(db, owner, &hash).await;

        let tx = db.write().await.expect("opening a write transaction");
        let deleted = tx.delete_api_key(id).await.expect("delete failed");
        tx.commit().await.expect("commit failed");
        assert!(deleted, "expected delete to return true, got false");

        let tx = db.read().await.expect("opening a read transaction");
        let not_found = tx.read_api_key_by_hash(&hash).await;
        tx.commit().await.expect("commit failed");
        assert!(
            not_found.is_err(),
            "key should be gone after delete, but read succeeded"
        );
    }

    #[test_trait]
    async fn delete_api_key_nonexistent(db: &impl DatabasePool) {
        let tx = db.write().await.expect("opening a write transaction");
        let result = tx.delete_api_key(Uuid::new_v4()).await;
        tx.rollback().await.expect("rollback failed");
        match result {
            Ok(false) => {}
            Ok(true) => panic!("delete of nonexistent key returned true"),
            Err(e) => panic!("delete of nonexistent key returned error: {e}"),
        }
    }
}

/// Registers user `id` inside `tx`, with a unique username and email.
async fn register(tx: &dyn database::DatabaseReadWrite, id: Uuid) {
    let username = format!("testuser-{id}");
    let email = format!("{username}@example.com");
    tx.register(id, username, "Test".into(), "User".into(), email)
        .await
        .expect("failed to register a test user");
}

/// Whether user `id` is committed, read in a transaction of its own.
async fn read_user_exists(db: &impl DatabasePool, id: Uuid) -> bool {
    let tx = db.read().await.expect("opening a read transaction");
    let result = tx.read_user(id).await;
    tx.commit().await.expect("commit failed");
    match result {
        Ok(_) => true,
        Err(e) if matches!(*e, DatabaseError::NotFound(_)) => false,
        Err(e) => panic!("read_user failed: {e}"),
    }
}

/// Creates and commits a user to own the keys under test, and returns its id.
///
/// Goes through `register` rather than raw SQL so the suite stays expressible in
/// terms of the traits alone. Uses a unique id, username and email per call: the
/// latter two are UNIQUE NOT NULL, so sharing them would make parallel trials
/// collide.
async fn create_test_user(db: &impl DatabasePool) -> Uuid {
    let id = Uuid::new_v4();
    let tx = db.write().await.expect("opening a write transaction");
    register(&*tx, id).await;
    tx.commit().await.expect("commit failed");
    id
}

/// Creates and commits a key owned by `owner`, and returns its id.
///
/// Hashes are UNIQUE, so each call derives its own rather than sharing one.
async fn create_owned_api_key(db: &impl DatabasePool, owner: Uuid, name: &str) -> Uuid {
    let tx = db.write().await.expect("opening a write transaction");
    let id = tx
        .create_api_key(
            owner,
            name.to_string(),
            format!("hash-{}", Uuid::new_v4()),
            serde_json::json!([]),
        )
        .await
        .expect("failed to create an api key")
        .id;
    tx.commit().await.expect("commit failed");
    id
}

/// Creates and commits a key with a given hash, and returns its id.
async fn create_owned_api_key_with_hash(
    db: &impl DatabasePool,
    owner: Uuid,
    hash: &str,
) -> Uuid {
    let tx = db.write().await.expect("opening a write transaction");
    let id = tx
        .create_api_key(
            owner,
            "hashed".into(),
            hash.to_string(),
            serde_json::json!([]),
        )
        .await
        .expect("failed to create an api key")
        .id;
    tx.commit().await.expect("commit failed");
    id
}

/// A patch for `id` that changes nothing; the tests set the fields they need on top of it.
fn empty_patch(id: Uuid) -> UserPatch {
    UserPatch {
        id,
        username: None,
        first_name: None,
        last_name: None,
        email: None,
        permissions: None,
    }
}
