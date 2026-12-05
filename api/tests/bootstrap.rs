mod common;

use stashden_api::bootstrap;
use stashden_api::config::BootstrapAdmin;
use stashden_api::users;
use stashden_core::role::Role;

fn admin(email: &str, password: &str) -> BootstrapAdmin {
    BootstrapAdmin {
        email: email.to_owned(),
        password: password.to_owned(),
    }
}

database_test!(
    without_credentials_an_empty_database_stays_empty,
    harness,
    {
        bootstrap::admin(&harness.state.db, None)
            .await
            .expect("nothing to create is not an error");

        assert_eq!(users::count(&harness.state.db).await.expect("count"), 0);
    }
);

database_test!(credentials_create_the_first_administrator, harness, {
    bootstrap::admin(
        &harness.state.db,
        Some(&admin("first@example.com", common::PASSWORD)),
    )
    .await
    .expect("bootstrapping");

    let created = harness.account_by_email("first@example.com").await;
    assert_eq!(created.role, Role::Admin);
    assert!(created.is_admin);
    assert_eq!(users::count(&harness.state.db).await.expect("count"), 1);
});

database_test!(credentials_are_ignored_once_any_account_exists, harness, {
    harness.account("existing@example.com", Role::Member).await;

    bootstrap::admin(
        &harness.state.db,
        Some(&admin("intruder@example.com", common::PASSWORD)),
    )
    .await
    .expect("skipping is not an error");

    assert_eq!(
        users::count(&harness.state.db).await.expect("count"),
        1,
        "a restart with leftover environment variables must not mint another administrator"
    );
});

database_test!(an_address_that_is_not_one_names_the_variable, harness, {
    let err = bootstrap::admin(
        &harness.state.db,
        Some(&admin("not-an-address", common::PASSWORD)),
    )
    .await
    .expect_err("an invalid address");

    assert!(
        format!("{err:#}").contains("BOOTSTRAP_ADMIN_EMAIL"),
        "{err:#}"
    );
    assert_eq!(users::count(&harness.state.db).await.expect("count"), 0);
});

database_test!(
    a_weak_password_creates_nothing_and_says_what_failed,
    harness,
    {
        let err = bootstrap::admin(&harness.state.db, Some(&admin("weak@example.com", "short")))
            .await
            .expect_err("a weak password");

        assert!(
            format!("{err:#}").contains("creating the bootstrap administrator"),
            "{err:#}"
        );
        assert_eq!(
            users::count(&harness.state.db).await.expect("count"),
            0,
            "the transaction rolls back, so the next start can try again"
        );
    }
);
