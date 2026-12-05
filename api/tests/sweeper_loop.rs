mod common;

use std::time::Duration;

use stashden_api::sweeper;
use stashden_core::blob::BlobHash;
use stashden_core::role::Role;

async fn until<F, Fut>(mut done: F) -> bool
where
    F: FnMut() -> Fut,
    Fut: std::future::Future<Output = bool>,
{
    for _ in 0..200 {
        if done().await {
            return true;
        }
        tokio::time::sleep(Duration::from_millis(25)).await;
    }
    false
}

database_test!(
    the_background_loop_purges_expired_rows_and_orphaned_blobs,
    harness,
    {
        let owner = harness.account("loop@example.com", Role::Member).await;
        let contents = b"orphaned before the loop starts";
        let hash = BlobHash::from(blake3::hash(contents));
        let node = harness.write(owner.id, "gone.txt", contents).await;
        harness.trash(&node).await;
        harness.purge(owner.id, node.id).await;

        sqlx::query(
            "INSERT INTO oidc_flows (state, verifier, expires_at)
         VALUES ('stale', 'verifier', now() - interval '1 minute'),
                ('live', 'verifier', now() + interval '10 minutes')",
        )
        .execute(&harness.state.db)
        .await
        .expect("seeding flows");

        sweeper::spawn(
            harness.state.clone(),
            Duration::from_millis(20),
            Duration::ZERO,
        );

        let swept = until(|| async {
            let flows: i64 = sqlx::query_scalar("SELECT count(*) FROM oidc_flows")
                .fetch_one(&harness.state.db)
                .await
                .expect("counting flows");
            flows == 1 && harness.blob(hash).await.is_none()
        })
        .await;

        assert!(
            swept,
            "one tick should clear both the expired flow and the orphaned blob"
        );
        assert!(!harness.blob_file_exists(hash).await);
        let remaining: String = sqlx::query_scalar("SELECT state FROM oidc_flows")
            .fetch_one(&harness.state.db)
            .await
            .expect("the live flow");
        assert_eq!(
            remaining, "live",
            "a flow still inside its window must survive the sweep"
        );
    }
);
