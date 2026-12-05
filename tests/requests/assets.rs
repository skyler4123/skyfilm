use axum_test::TestServer;
use loco_rs::testing::prelude::*;
use serial_test::serial;
use skyfilm::app::App;
use skyfilm::dtos::files::{FolderContentsResponse, FolderMutationResponse};
use skyfilm::dtos::projects::{ProjectMutationResponse, ProjectsResponse, ValidationErrors};
use skyfilm::models::{folders, organizations, projects};

use crate::factories::prelude::*;

async fn create_project(request: &TestServer, name: &str) -> String {
    let res = request
        .post("/projects.json")
        .json(&serde_json::json!({
            "name": name,
            "logline": null,
            "status": "draft",
        }))
        .await;
    assert_eq!(res.status_code(), 201);
    let created: ProjectMutationResponse = serde_json::from_str(&res.text()).expect("create JSON");
    created.project.uid
}

#[tokio::test]
#[serial]
async fn assets_shells_contain_no_records_and_json_is_scoped() {
    request::<App, _, _>(|request, ctx| async move {
        let project_uid = create_project(&request, "Hidden Apollo").await;
        let project = projects::Model::find_by_uid(&ctx.db, project_uid.parse().expect("uid"))
            .await
            .expect("project");
        let root = project
            .folder(&ctx.db)
            .await
            .expect("folder query")
            .expect("root folder");
        let child = folders::Model::create_child(
            &ctx.db,
            &project,
            &root,
            &folders::FolderParams {
                name: "Hidden Shots".to_string(),
            },
        )
        .await
        .expect("child folder");

        let res = request.get("/assets").content_type("text/html").await;
        assert_eq!(res.status_code(), 200);
        let text = res.text();
        assert!(text.contains(r#"data-controller="assets--index""#));
        assert!(text.contains(r#"data-assets--index-json-url-value="/assets.json""#));
        assert!(text.contains(r#"data-testid="assets-page""#));
        assert!(!text.contains("Hidden Apollo"));
        assert!(!text.contains("Hidden Shots"));

        let res = request.get("/assets.json").await;
        assert_eq!(res.status_code(), 200);
        let body: ProjectsResponse = serde_json::from_str(&res.text()).expect("assets JSON");
        assert_eq!(body.projects.len(), 1);
        assert_eq!(body.projects[0].name, "Hidden Apollo");

        let shell_url = format!("/projects/{project_uid}/assets");
        let res = request.get(&shell_url).content_type("text/html").await;
        assert_eq!(res.status_code(), 200);
        let text = res.text();
        assert!(text.contains(r#"data-controller="assets--folder""#));
        assert!(text.contains(&format!(
            r#"data-assets--folder-json-url-value="/projects/{project_uid}/assets.json""#
        )));
        assert!(text.contains(r#"data-testid="assets-folder-page""#));
        assert!(!text.contains("Hidden Apollo"));
        assert!(!text.contains("Hidden Shots"));

        let res = request.get(&format!("{shell_url}.json")).await;
        assert_eq!(res.status_code(), 200);
        let body: FolderContentsResponse = serde_json::from_str(&res.text()).expect("folder JSON");
        assert_eq!(body.project.name, "Hidden Apollo");
        assert_eq!(body.folder.uid, root.uid.to_string());
        assert_eq!(body.breadcrumb.len(), 1);
        assert_eq!(
            body.folders.len(),
            2,
            "the system Shots folder plus the child"
        );
        assert!(body.folders.iter().any(|folder| folder.name == "Shots"));
        assert!(body
            .folders
            .iter()
            .any(|folder| folder.name == "Hidden Shots"));
        assert_eq!(body.files.len(), 0);

        let nested_url = format!("/projects/{project_uid}/assets/{}", child.uid);
        let res = request.get(&nested_url).content_type("text/html").await;
        assert_eq!(res.status_code(), 200);
        let text = res.text();
        assert!(text.contains(&format!(
            r#"data-assets--folder-json-url-value="/projects/{project_uid}/assets/{}.json""#,
            child.uid
        )));
        assert!(!text.contains("Hidden Shots"));

        let res = request.get(&format!("{nested_url}.json")).await;
        assert_eq!(res.status_code(), 200);
        let body: FolderContentsResponse = serde_json::from_str(&res.text()).expect("nested JSON");
        assert_eq!(body.folder.uid, child.uid.to_string());
        assert_eq!(
            body.breadcrumb
                .iter()
                .map(|folder| folder.name.as_str())
                .collect::<Vec<_>>(),
            vec!["Files", "Hidden Shots"]
        );
    })
    .await;
}

#[tokio::test]
#[serial]
async fn folder_json_filters_files_by_kind() {
    request::<App, _, _>(|request, ctx| async move {
        let organization = organizations::Model::find_by_slug(&ctx.db, organizations::DEFAULT_SLUG)
            .await
            .expect("default organization");
        let project = project()
            .for_organization(&organization)
            .create(&ctx.db)
            .await
            .expect("project");
        let root = project
            .folder(&ctx.db)
            .await
            .expect("folder query")
            .expect("root folder");
        for kind in ["image", "audio", "video"] {
            file()
                .for_folder(&root)
                .kind(kind)
                .create(&ctx.db)
                .await
                .expect("file metadata");
        }

        let url = format!("/projects/{}/assets.json?kind=audio", project.uid);
        let res = request.get(&url).await;
        assert_eq!(res.status_code(), 200);
        let body: FolderContentsResponse = serde_json::from_str(&res.text()).expect("folder JSON");
        assert_eq!(body.files.len(), 1);
        assert_eq!(body.files[0].kind, "audio");

        let res = request
            .get(&format!("/projects/{}/assets.json?kind=text", project.uid))
            .await;
        assert_eq!(res.status_code(), 422);
        let errors: ValidationErrors = serde_json::from_str(&res.text()).expect("error JSON");
        assert!(errors
            .errors
            .iter()
            .any(|error| error.field == "kind" && error.code == "invalid"));
    })
    .await;
}

#[tokio::test]
#[serial]
async fn can_create_nested_folders_and_reject_invalid_or_cross_project_requests() {
    request::<App, _, _>(|request, ctx| async move {
        let project_uid = create_project(&request, "Folder Apollo").await;
        let project = projects::Model::find_by_uid(&ctx.db, project_uid.parse().expect("uid"))
            .await
            .expect("project");
        let root = project
            .folder(&ctx.db)
            .await
            .expect("folder query")
            .expect("root folder");

        let res = request
            .post(&format!(
                "/projects/{project_uid}/assets/{}/folders",
                root.uid
            ))
            .json(&serde_json::json!({ "name": "Shots" }))
            .await;
        assert_eq!(res.status_code(), 422, "Shots is a reserved system folder");

        let shots = folders::Model::find_shots_for_project(&ctx.db, project.id)
            .await
            .expect("the project's system Shots folder");
        let shots_uid = shots.uid;

        let res = request
            .post(&format!(
                "/projects/{project_uid}/assets/{shots_uid}/folders"
            ))
            .json(&serde_json::json!({ "name": "Day 1" }))
            .await;
        assert_eq!(res.status_code(), 201);
        let created: FolderMutationResponse =
            serde_json::from_str(&res.text()).expect("folder JSON");
        assert_eq!(created.message, "assets-toast-folder-created");
        assert_eq!(created.folder.name, "Day 1");

        let res = request
            .post(&format!(
                "/projects/{project_uid}/assets/{shots_uid}/folders"
            ))
            .json(&serde_json::json!({ "name": "Day 1" }))
            .await;
        assert_eq!(res.status_code(), 422);
        let errors: ValidationErrors = serde_json::from_str(&res.text()).expect("error JSON");
        assert!(errors
            .errors
            .iter()
            .any(|error| error.field == "name" && error.code == "taken"));

        let res = request
            .post(&format!(
                "/projects/{project_uid}/assets/{shots_uid}/folders"
            ))
            .json(&serde_json::json!({ "name": "   " }))
            .await;
        assert_eq!(res.status_code(), 422);
        let errors: ValidationErrors = serde_json::from_str(&res.text()).expect("error JSON");
        assert!(errors
            .errors
            .iter()
            .any(|error| error.field == "name" && error.code == "required"));

        let other_project_uid = create_project(&request, "Other Apollo").await;
        let res = request
            .get(&format!(
                "/projects/{other_project_uid}/assets/{shots_uid}.json"
            ))
            .await;
        assert_eq!(res.status_code(), 404);
        let errors: ValidationErrors = serde_json::from_str(&res.text()).expect("error JSON");
        assert!(errors.errors.iter().any(|error| error.code == "not_found"));

        let res = request
            .get(&format!("/projects/{project_uid}/assets/{shots_uid}.json"))
            .await;
        assert_eq!(res.status_code(), 200);
        let body: FolderContentsResponse = serde_json::from_str(&res.text()).expect("folder JSON");
        assert_eq!(body.breadcrumb.len(), 2);
        assert_eq!(body.breadcrumb[1].name, "Shots");
        assert_eq!(body.folders.len(), 1);
        assert_eq!(body.folders[0].name, "Day 1");
    })
    .await;
}
