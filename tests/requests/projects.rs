use axum::http::{header, HeaderValue};
use loco_rs::testing::prelude::*;
use serial_test::serial;
use skyfilm::app::App;
use skyfilm::dtos::projects::{
    MessageResponse, ProjectEnvelope, ProjectMutationResponse, ProjectsResponse, ValidationErrors,
};

use crate::factories::prelude::*;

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
        let project = project()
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
        assert!(
            text.contains(r#"data-projects--index-project-url-template-value="/projects/{uid}""#)
        );
        assert!(text.contains(
            r#"data-projects--index-assets-url-template-value="/projects/{uid}/assets""#
        ));
        assert!(text.contains(r#"data-projects--index-target="content""#));
        assert!(text.contains(r#"data-projects--index-target="toolbar""#));
        assert!(text.contains(r#"data-testid="projects-new""#));
        assert!(text.contains(r#"data-testid="projects-filter-all""#));
        assert!(text.contains(r#"data-testid="projects-filter-draft""#));
        assert!(text.contains(r#"data-testid="project-search""#));
        assert!(text.contains(r#"data-testid="project-sort""#));
        assert!(
            !text.contains("Hidden Apollo"),
            "the shell must not embed page records"
        );
        assert!(
            !text.contains(&project.uid.to_string()),
            "the shell must not embed record identifiers"
        );
        assert!(
            text.contains(r#"data-filter-count="all"></span>"#),
            "tab counts are record-derived and must start empty"
        );

        let dictionary = client_i18n(&text);
        assert_eq!(dictionary["projects-empty-title"], "No projects yet");
        assert_eq!(
            dictionary["projects-no-matches-title"],
            "No matching projects"
        );
        assert_eq!(dictionary["projects-toast-created"], "Project created.");
        assert_eq!(dictionary["projects-open"], "Open");
    })
    .await;
}

#[tokio::test]
#[serial]
async fn json_lists_local_projects_without_authentication() {
    request::<App, _, _>(|request, ctx| async move {
        let project = project()
            .name("Local Apollo")
            .create(&ctx.db)
            .await
            .expect("project");

        let res = request.get("/projects.json").await;
        assert_eq!(res.status_code(), 200);
        let body: ProjectsResponse = serde_json::from_str(&res.text()).expect("projects JSON");
        assert_eq!(body.projects.len(), 1);
        assert_eq!(body.projects[0].name, "Local Apollo");
        assert_eq!(body.projects[0].uid, project.uid.to_string());

        let res = request
            .get("/projects")
            .add_header(header::ACCEPT, HeaderValue::from_static("application/json"))
            .await;
        assert_eq!(res.status_code(), 200);
        assert!(res.text().contains("\"Local Apollo\""));
    })
    .await;
}

#[tokio::test]
#[serial]
async fn can_create_read_update_and_delete_a_project() {
    request::<App, _, _>(|request, ctx| async move {
        let res = request
            .post("/projects.json")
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
        assert_eq!(saved.name, "Apollo");

        let res = request.get(&format!("/projects/{uid}.json")).await;
        assert_eq!(res.status_code(), 200);
        let body: ProjectEnvelope = serde_json::from_str(&res.text()).expect("show JSON");
        assert_eq!(body.project.name, "Apollo");

        let res = request
            .patch(&format!("/projects/{uid}.json"))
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

        let res = request.delete(&format!("/projects/{uid}.json")).await;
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
    request::<App, _, _>(|request, _ctx| async move {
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
            let res = request.post("/projects.json").json(&payload).await;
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
async fn missing_projects_return_not_found() {
    request::<App, _, _>(|request, _ctx| async move {
        let uid = uuid::Uuid::new_v4();

        for res in [
            request.get(&format!("/projects/{uid}.json")).await,
            request
                .patch(&format!("/projects/{uid}.json"))
                .json(&serde_json::json!({
                    "name": "Stolen",
                    "logline": null,
                    "status": "draft",
                }))
                .await,
            request.delete(&format!("/projects/{uid}.json")).await,
        ] {
            assert_eq!(res.status_code(), 404);
            let errors: ValidationErrors = serde_json::from_str(&res.text()).expect("error JSON");
            assert!(errors.errors.iter().any(|error| error.code == "not_found"));
        }
    })
    .await;
}

#[tokio::test]
#[serial]
async fn list_pagination_is_returned_in_the_envelope() {
    request::<App, _, _>(|request, ctx| async move {
        for name in ["One", "Two", "Three"] {
            project().name(name).create(&ctx.db).await.expect("project");
        }

        let res = request.get("/projects.json?page=1&page_size=2").await;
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

#[tokio::test]
#[serial]
async fn list_returns_card_counts_filters_searches_and_sorts() {
    request::<App, _, _>(|request, ctx| async move {
        let apollo = project()
            .name("Apollo")
            .logline("A moon mission.")
            .status("draft")
            .create(&ctx.db)
            .await
            .expect("apollo");
        let neon = project()
            .name("Neon Meridian")
            .logline("A harbor courier intercepts a workprint.")
            .status("active")
            .create(&ctx.db)
            .await
            .expect("neon");
        let _solstice = project()
            .name("Solstice 9")
            .logline("A conservatory's final bloom.")
            .status("archived")
            .create(&ctx.db)
            .await
            .expect("solstice");

        scene()
            .for_project(&neon)
            .create(&ctx.db)
            .await
            .expect("scene");
        shot()
            .for_project(&neon)
            .create(&ctx.db)
            .await
            .expect("shot");
        shot()
            .for_project(&neon)
            .with_active_version()
            .create(&ctx.db)
            .await
            .expect("active shot");
        shot()
            .for_project(&apollo)
            .create(&ctx.db)
            .await
            .expect("apollo shot");

        let res = request.get("/projects.json").await;
        assert_eq!(res.status_code(), 200);
        let body: ProjectsResponse = serde_json::from_str(&res.text()).expect("projects JSON");
        assert_eq!(body.counts.all, 3);
        assert_eq!(body.counts.draft, 1);
        assert_eq!(body.counts.active, 1);
        assert_eq!(body.counts.archived, 1);

        let neon_item = body
            .projects
            .iter()
            .find(|project| project.uid == neon.uid.to_string())
            .expect("neon card");
        assert_eq!(neon_item.scene_count, 1);
        assert_eq!(neon_item.shot_count, 2);
        assert_eq!(neon_item.completed_shot_count, 1);
        assert_eq!(neon_item.default_width, 1920);
        assert_eq!(neon_item.default_height, 1080);
        assert_eq!(neon_item.default_fps, 24);

        let res = request.get("/projects.json?status=active").await;
        assert_eq!(res.status_code(), 200);
        let body: ProjectsResponse = serde_json::from_str(&res.text()).expect("filtered JSON");
        assert_eq!(body.projects.len(), 1);
        assert_eq!(body.projects[0].name, "Neon Meridian");
        assert_eq!(body.counts.all, 3, "tab counts stay global");

        for query in ["neon", "harbor"] {
            let res = request.get(&format!("/projects.json?q={query}")).await;
            assert_eq!(res.status_code(), 200);
            let body: ProjectsResponse = serde_json::from_str(&res.text()).expect("search JSON");
            assert_eq!(body.projects.len(), 1);
            assert_eq!(body.projects[0].name, "Neon Meridian");
        }

        let res = request.get("/projects.json?sort=name").await;
        let body: ProjectsResponse = serde_json::from_str(&res.text()).expect("name sort JSON");
        let names = body
            .projects
            .iter()
            .map(|project| project.name.as_str())
            .collect::<Vec<_>>();
        assert_eq!(names, ["Apollo", "Neon Meridian", "Solstice 9"]);

        let res = request.get("/projects.json?sort=shots").await;
        let body: ProjectsResponse = serde_json::from_str(&res.text()).expect("shot sort JSON");
        assert_eq!(body.projects[0].name, "Neon Meridian");

        let res = request
            .get("/projects.json?sort=name&page=2&page_size=2")
            .await;
        let body: ProjectsResponse = serde_json::from_str(&res.text()).expect("paged JSON");
        assert_eq!(body.projects.len(), 1);
        assert_eq!(body.projects[0].name, "Solstice 9");
        assert_eq!(body.pagination.total_pages, 2);
    })
    .await;
}

#[tokio::test]
#[serial]
async fn invalid_list_filters_return_validation_errors() {
    request::<App, _, _>(|request, _ctx| async move {
        for (path, field) in [
            ("/projects.json?status=bogus", "status"),
            ("/projects.json?sort=bogus", "sort"),
        ] {
            let res = request.get(path).await;
            assert_eq!(res.status_code(), 422);
            let errors: ValidationErrors =
                serde_json::from_str(&res.text()).expect("validation JSON");
            assert!(
                errors
                    .errors
                    .iter()
                    .any(|error| error.field == field && error.code == "invalid"),
                "expected {field}/invalid in {errors:?}"
            );
        }
    })
    .await;
}
