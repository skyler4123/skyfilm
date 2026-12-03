use axum::http::{HeaderName, HeaderValue};
use loco_rs::testing::prelude::*;
use serial_test::serial;
use skyfilm::app::App;
use skyfilm::dtos::projects::{
    MessageResponse, ProjectEnvelope, ProjectMutationResponse, ProjectsResponse, ValidationErrors,
};
use skyfilm::models::users;

use crate::factories::prelude::*;

fn token_for(ctx: &loco_rs::app::AppContext, user: &users::Model) -> String {
    let jwt = ctx
        .config
        .get_jwt_config()
        .expect("JWT config should exist");
    user.generate_jwt(&jwt.secret, jwt.expiration)
        .expect("test token should be generated")
}

fn auth_header(token: &str) -> (HeaderName, HeaderValue) {
    (
        HeaderName::from_static("authorization"),
        HeaderValue::from_str(&format!("Bearer {token}")).expect("auth header should be valid"),
    )
}

fn client_i18n(text: &str) -> serde_json::Value {
    let marker = r#"<script type="application/json" id="client-i18n">"#;
    let start = text.find(marker).expect("shell should include client i18n") + marker.len();
    let end = text[start..]
        .find("</script>")
        .expect("client i18n should close")
        + start;
    serde_json::from_str(&text[start..end]).expect("client i18n should be valid JSON")
}

#[tokio::test]
#[serial]
async fn shell_contains_no_records() {
    request::<App, _, _>(|request, ctx| async move {
        let user = user()
            .email("shell@example.com")
            .create(&ctx.db)
            .await
            .expect("user");
        let organization = organization()
            .name("Shell Studio")
            .create(&ctx.db)
            .await
            .expect("organization");
        organization_membership()
            .for_organization(&organization)
            .for_user(&user)
            .create(&ctx.db)
            .await
            .expect("membership");
        let project = project()
            .for_organization(&organization)
            .name("Hidden Apollo")
            .create(&ctx.db)
            .await
            .expect("project");

        // Loco's request harness defaults to application/json; a browser sends
        // text/html and expects the shell branch.
        let res = request.get("/projects").content_type("text/html").await;

        assert_eq!(res.status_code(), 200);
        let text = res.text();
        assert!(text.contains(r#"data-controller="projects--index""#));
        assert!(text.contains(r#"data-projects--index-json-url-value="/projects.json""#));
        assert!(text
            .contains(r#"data-projects--index-member-url-template-value="/projects/{uid}.json""#));
        assert!(text.contains(r#"data-projects--index-target="content""#));
        assert!(text.contains(r#"data-testid="projects-new""#));
        assert!(
            !text.contains("Hidden Apollo"),
            "the shell must not embed page records"
        );
        assert!(
            !text.contains(&project.uid.to_string()),
            "the shell must not embed record identifiers"
        );

        let dictionary = client_i18n(&text);
        assert_eq!(dictionary["projects-title"], "Projects");
        assert_eq!(dictionary["projects-empty-title"], "No projects yet");
        assert_eq!(dictionary["projects-toast-created"], "Project created.");
    })
    .await;
}

#[tokio::test]
#[serial]
async fn json_requires_authentication() {
    request::<App, _, _>(|request, _ctx| async move {
        let res = request.get("/projects.json").await;
        assert_eq!(res.status_code(), 401);

        let res = request
            .get("/projects")
            .add_header(
                HeaderName::from_static("accept"),
                HeaderValue::from_static("application/json"),
            )
            .await;
        assert_eq!(res.status_code(), 401);
    })
    .await;
}

#[tokio::test]
#[serial]
async fn json_is_scoped_to_the_users_organizations() {
    request::<App, _, _>(|request, ctx| async move {
        let user_a = user()
            .email("alpha@example.com")
            .create(&ctx.db)
            .await
            .expect("user a");
        let org_a = organization()
            .name("Alpha Studio")
            .create(&ctx.db)
            .await
            .expect("org a");
        organization_membership()
            .for_organization(&org_a)
            .for_user(&user_a)
            .create(&ctx.db)
            .await
            .expect("membership a");
        project()
            .for_organization(&org_a)
            .name("Apollo")
            .create(&ctx.db)
            .await
            .expect("project a");

        let user_b = user()
            .email("beta@example.com")
            .create(&ctx.db)
            .await
            .expect("user b");
        let org_b = organization()
            .name("Beta Studio")
            .create(&ctx.db)
            .await
            .expect("org b");
        organization_membership()
            .for_organization(&org_b)
            .for_user(&user_b)
            .create(&ctx.db)
            .await
            .expect("membership b");
        project()
            .for_organization(&org_b)
            .name("Borealis")
            .create(&ctx.db)
            .await
            .expect("project b");
        project()
            .name("Unscoped")
            .create(&ctx.db)
            .await
            .expect("unscoped project");

        let (key, value) = auth_header(&token_for(&ctx, &user_a));
        let res = request.get("/projects.json").add_header(key, value).await;
        assert_eq!(res.status_code(), 200);
        let body: ProjectsResponse = serde_json::from_str(&res.text()).expect("projects JSON");
        assert_eq!(body.projects.len(), 1);
        assert_eq!(body.projects[0].name, "Apollo");
        assert_eq!(body.pagination.total_items, 1);

        let (key, value) = auth_header(&token_for(&ctx, &user_b));
        let res = request.get("/projects.json").add_header(key, value).await;
        assert_eq!(res.status_code(), 200);
        let body: ProjectsResponse = serde_json::from_str(&res.text()).expect("projects JSON");
        assert_eq!(body.projects.len(), 1);
        assert_eq!(body.projects[0].name, "Borealis");
    })
    .await;
}

#[tokio::test]
#[serial]
async fn can_create_read_update_and_delete_a_project() {
    request::<App, _, _>(|request, ctx| async move {
        let user = user()
            .email("crud@example.com")
            .create(&ctx.db)
            .await
            .expect("user");
        let organization = organization()
            .name("CRUD Studio")
            .create(&ctx.db)
            .await
            .expect("organization");
        organization_membership()
            .for_organization(&organization)
            .for_user(&user)
            .create(&ctx.db)
            .await
            .expect("membership");
        let token = token_for(&ctx, &user);

        let (key, value) = auth_header(&token);
        let res = request
            .post("/projects.json")
            .add_header(key, value)
            .json(&serde_json::json!({
                "name": "Apollo",
                "logline": "A mission to the moon.",
                "status": "active",
            }))
            .await;
        assert_eq!(res.status_code(), 201);
        let created: ProjectMutationResponse =
            serde_json::from_str(&res.text()).expect("create JSON");
        assert_eq!(created.message, "projects-toast-created");
        assert_eq!(created.project.name, "Apollo");
        assert_eq!(created.project.status, "active");
        let uid = uuid::Uuid::parse_str(&created.project.uid).expect("project uid");

        let saved = skyfilm::models::projects::Model::find_by_uid(&ctx.db, uid)
            .await
            .expect("project should be saved");
        assert_eq!(saved.organization_id, Some(organization.id));

        let (key, value) = auth_header(&token);
        let res = request
            .get(&format!("/projects/{uid}.json"))
            .add_header(key, value)
            .await;
        assert_eq!(res.status_code(), 200);
        let body: ProjectEnvelope = serde_json::from_str(&res.text()).expect("show JSON");
        assert_eq!(body.project.name, "Apollo");

        let (key, value) = auth_header(&token);
        let res = request
            .patch(&format!("/projects/{uid}.json"))
            .add_header(key, value)
            .json(&serde_json::json!({
                "name": "Apollo 2",
                "logline": "A revised mission.",
                "status": "archived",
            }))
            .await;
        assert_eq!(res.status_code(), 200);
        let updated: ProjectMutationResponse =
            serde_json::from_str(&res.text()).expect("update JSON");
        assert_eq!(updated.message, "projects-toast-updated");
        assert_eq!(updated.project.name, "Apollo 2");
        assert_eq!(updated.project.status, "archived");

        let (key, value) = auth_header(&token);
        let res = request
            .delete(&format!("/projects/{uid}.json"))
            .add_header(key, value)
            .await;
        assert_eq!(res.status_code(), 200);
        let deleted: MessageResponse = serde_json::from_str(&res.text()).expect("delete JSON");
        assert_eq!(deleted.message, "projects-toast-deleted");
        assert!(
            skyfilm::models::projects::Model::find_by_uid(&ctx.db, uid)
                .await
                .is_err(),
            "the project should be gone"
        );
    })
    .await;
}

#[tokio::test]
#[serial]
async fn validation_errors_use_the_stable_envelope() {
    request::<App, _, _>(|request, ctx| async move {
        let user = user()
            .email("validation@example.com")
            .create(&ctx.db)
            .await
            .expect("user");
        let organization = organization().create(&ctx.db).await.expect("organization");
        organization_membership()
            .for_organization(&organization)
            .for_user(&user)
            .create(&ctx.db)
            .await
            .expect("membership");
        let token = token_for(&ctx, &user);

        for (payload, field, code) in [
            (
                serde_json::json!({ "name": "", "logline": null, "status": "draft" }),
                "name",
                "required",
            ),
            (
                serde_json::json!({ "name": "x".repeat(121), "logline": null, "status": "draft" }),
                "name",
                "length",
            ),
            (
                serde_json::json!({ "name": "Apollo", "logline": "x".repeat(2001), "status": "draft" }),
                "logline",
                "too_long",
            ),
            (
                serde_json::json!({ "name": "Apollo", "logline": null, "status": "bogus" }),
                "status",
                "invalid",
            ),
        ] {
            let (key, value) = auth_header(&token);
            let res = request
                .post("/projects.json")
                .add_header(key, value)
                .json(&payload)
                .await;
            assert_eq!(res.status_code(), 422);
            let errors: ValidationErrors =
                serde_json::from_str(&res.text()).expect("validation JSON");
            assert!(
                errors
                    .errors
                    .iter()
                    .any(|error| error.field == field && error.code == code),
                "expected {field}/{code}, got {errors:?}"
            );
        }
    })
    .await;
}

#[tokio::test]
#[serial]
async fn another_user_cannot_read_or_mutate_a_project() {
    request::<App, _, _>(|request, ctx| async move {
        let owner = user()
            .email("owner@example.com")
            .create(&ctx.db)
            .await
            .expect("owner");
        let organization = organization().create(&ctx.db).await.expect("organization");
        organization_membership()
            .for_organization(&organization)
            .for_user(&owner)
            .create(&ctx.db)
            .await
            .expect("membership");
        let project = project()
            .for_organization(&organization)
            .name("Private Apollo")
            .create(&ctx.db)
            .await
            .expect("project");

        let other = user()
            .email("other@example.com")
            .create(&ctx.db)
            .await
            .expect("other user");
        let other_token = token_for(&ctx, &other);
        let uid = project.uid;

        for res in [
            {
                let (key, value) = auth_header(&other_token);
                request
                    .get(&format!("/projects/{uid}.json"))
                    .add_header(key, value)
                    .await
            },
            {
                let (key, value) = auth_header(&other_token);
                request
                    .patch(&format!("/projects/{uid}.json"))
                    .add_header(key, value)
                    .json(&serde_json::json!({
                        "name": "Stolen",
                        "logline": null,
                        "status": "draft",
                    }))
                    .await
            },
            {
                let (key, value) = auth_header(&other_token);
                request
                    .delete(&format!("/projects/{uid}.json"))
                    .add_header(key, value)
                    .await
            },
        ] {
            assert_eq!(res.status_code(), 404);
            let errors: ValidationErrors = serde_json::from_str(&res.text()).expect("error JSON");
            assert!(errors.errors.iter().any(|error| error.code == "not_found"));
        }

        assert!(
            skyfilm::models::projects::Model::find_by_uid(&ctx.db, uid)
                .await
                .is_ok(),
            "the owner's project must still exist"
        );
    })
    .await;
}

#[tokio::test]
#[serial]
async fn list_pagination_is_returned_in_the_envelope() {
    request::<App, _, _>(|request, ctx| async move {
        let user = user()
            .email("pagination@example.com")
            .create(&ctx.db)
            .await
            .expect("user");
        let organization = organization().create(&ctx.db).await.expect("organization");
        organization_membership()
            .for_organization(&organization)
            .for_user(&user)
            .create(&ctx.db)
            .await
            .expect("membership");
        for name in ["One", "Two", "Three"] {
            project()
                .for_organization(&organization)
                .name(name)
                .create(&ctx.db)
                .await
                .expect("project");
        }

        let (key, value) = auth_header(&token_for(&ctx, &user));
        let res = request
            .get("/projects.json?page=1&page_size=2")
            .add_header(key, value)
            .await;
        assert_eq!(res.status_code(), 200);
        let body: ProjectsResponse = serde_json::from_str(&res.text()).expect("projects JSON");
        assert_eq!(body.projects.len(), 2);
        assert_eq!(body.pagination.total_items, 3);
        assert_eq!(body.pagination.total_pages, 2);
        assert_eq!(body.pagination.page, 1);
        assert_eq!(body.pagination.page_size, 2);
    })
    .await;
}
