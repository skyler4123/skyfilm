use loco_rs::testing::prelude::*;
use serial_test::serial;
use skyfilm::app::App;

use crate::factories::prelude::*;

#[tokio::test]
#[serial]
async fn can_create_organization_and_membership() {
    let boot = boot_test::<App>()
        .await
        .expect("Failed to boot test application");
    let db = &boot.app_context.db;

    let organization = organization()
        .name("Skyfilm Collective")
        .plan_tier("studio")
        .create(db)
        .await
        .expect("organization should be created");

    assert!(!organization.uid.is_nil());
    assert_eq!(organization.name, "Skyfilm Collective");
    assert_eq!(organization.plan_tier, "studio");
    assert_eq!(organization.status, "active");
    assert!(organization.slug.starts_with("org-"));

    let user = user()
        .name("Ada Director")
        .create(db)
        .await
        .expect("user should be created");

    let membership = organization_membership()
        .for_organization(&organization)
        .for_user(&user)
        .role("owner")
        .create(db)
        .await
        .expect("membership should be created");

    assert_eq!(membership.organization_id, organization.id);
    assert_eq!(membership.user_id, user.id);
    assert_eq!(membership.role, "owner");

    let found = skyfilm::models::organizations::Model::find_by_uid(db, organization.uid)
        .await
        .expect("organization should be found by uid");
    assert_eq!(found.id, organization.id);

    let by_slug = skyfilm::models::organizations::Model::find_by_slug(db, &organization.slug)
        .await
        .expect("organization should be found by slug");
    assert_eq!(by_slug.id, organization.id);

    let memberships = organization
        .memberships(db)
        .await
        .expect("memberships should load");
    assert_eq!(memberships.len(), 1);
    assert_eq!(memberships[0].id, membership.id);

    let users = organization.users(db).await.expect("users should load");
    assert_eq!(users.len(), 1);
    assert_eq!(users[0].id, user.id);

    let organizations = user
        .organizations(db)
        .await
        .expect("organizations should load");
    assert_eq!(organizations.len(), 1);
    assert_eq!(organizations[0].id, organization.id);

    assert_eq!(
        membership
            .organization(db)
            .await
            .expect("membership organization should load")
            .id,
        organization.id
    );
    assert_eq!(
        membership
            .user(db)
            .await
            .expect("membership user should load")
            .id,
        user.id
    );
}

#[tokio::test]
#[serial]
async fn duplicate_membership_is_rejected() {
    let boot = boot_test::<App>()
        .await
        .expect("Failed to boot test application");
    let db = &boot.app_context.db;

    let organization = organization().create(db).await.expect("organization");
    let user = user().create(db).await.expect("user");

    organization_membership()
        .for_organization(&organization)
        .for_user(&user)
        .create(db)
        .await
        .expect("first membership should be created");

    let duplicate = organization_membership()
        .for_organization(&organization)
        .for_user(&user)
        .create(db)
        .await;

    assert!(
        duplicate.is_err(),
        "the organization/user pair must be unique"
    );
}
