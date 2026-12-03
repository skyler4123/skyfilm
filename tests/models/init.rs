use loco_rs::testing::prelude::*;
use sea_orm::{EntityTrait, PaginatorTrait};
use serial_test::serial;
use skyfilm::{
    app::App,
    initializers::init,
    models::{organization_memberships, organizations, users},
};

#[tokio::test]
#[serial]
async fn init_creates_the_default_records_once() {
    let boot = boot_test::<App>()
        .await
        .expect("Failed to boot test application");
    let db = &boot.app_context.db;

    let organization = organizations::Model::find_by_slug(db, organizations::DEFAULT_SLUG)
        .await
        .expect("Init should create the default organization");
    let user = users::Model::find_by_email(db, users::DEFAULT_EMAIL)
        .await
        .expect("Init should create the default user");
    organization_memberships::Model::find_by_pair(db, organization.id, user.id)
        .await
        .expect("Init should create the owner membership");

    assert_eq!(user.pid, users::DEFAULT_PID);
    assert!(user.verify_password(users::DEFAULT_PASSWORD));

    // Starting the app again must not duplicate or rewrite the defaults.
    init::ensure_defaults(db)
        .await
        .expect("Init should be idempotent");
    init::ensure_defaults(db)
        .await
        .expect("Init should be idempotent");

    assert_eq!(
        organizations::Entity::find().count(db).await.unwrap(),
        1,
        "there should be exactly one organization"
    );
    assert_eq!(
        users::Entity::find().count(db).await.unwrap(),
        1,
        "there should be exactly one user"
    );
    assert_eq!(
        organization_memberships::Entity::find()
            .count(db)
            .await
            .unwrap(),
        1,
        "there should be exactly one membership"
    );
}
