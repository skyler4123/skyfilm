use std::path::Path;

use axum_test::multipart::{MultipartForm, Part};
use axum_test::TestServer;
use loco_rs::testing::prelude::*;
use serial_test::serial;
use skyfilm::app::App;
use skyfilm::dtos::common::{MessageResponse, ValidationErrors};
use skyfilm::dtos::files::{FileEnvelope, FileMutationResponse, FolderResponse};
use skyfilm::dtos::projects::ProjectMutationResponse;
use skyfilm::models::{files, folders, projects};

use crate::factories::prelude::*;

const SAMPLE_PNG: &[u8] = include_bytes!("../../sample/image/sample.png");
const SAMPLE_MP3: &[u8] = include_bytes!("../../sample/audio/sample.mp3");
const SAMPLE_MP4: &[u8] = include_bytes!("../../sample/video/sample.mp4");

fn upload_form(bytes: &'static [u8], filename: &str, content_type: &str) -> MultipartForm {
    MultipartForm::new().add_part(
        "file",
        Part::bytes(bytes)
            .file_name(filename)
            .mime_type(content_type),
    )
}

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
async fn can_upload_list_download_and_delete_sample_media() {
    request::<App, _, _>(|request, ctx| async move {
        let project_uid = create_project(&request, "Media Apollo").await;

        let project = projects::Model::find_by_uid(&ctx.db, project_uid.parse().expect("uid"))
            .await
            .expect("project");
        let folder = project
            .folder(&ctx.db)
            .await
            .expect("folder query")
            .expect("creating a project must create its folder");
        assert_eq!(folder.name, folders::DEFAULT_NAME);

        let samples = [
            ("sample.png", "image/png", "image", SAMPLE_PNG),
            ("sample.mp3", "audio/mpeg", "audio", SAMPLE_MP3),
            ("sample.mp4", "video/mp4", "video", SAMPLE_MP4),
        ];

        for (filename, content_type, kind, bytes) in samples {
            let res = request
                .post(&format!("/projects/{project_uid}/folder/files"))
                .multipart(upload_form(bytes, filename, content_type))
                .await;
            assert_eq!(res.status_code(), 201, "{} should upload", filename);
            let created: FileMutationResponse =
                serde_json::from_str(&res.text()).expect("upload JSON");
            assert_eq!(created.message, "files-toast-uploaded");
            assert_eq!(created.file.original_name, filename);
            assert_eq!(created.file.content_type, content_type);
            assert_eq!(created.file.kind, kind);
            assert_eq!(created.file.byte_size, i64::try_from(bytes.len()).unwrap());
            assert_eq!(created.file.checksum.len(), 64);

            let file_uid = created.file.uid;

            let res = request.get(&format!("/files/{file_uid}")).await;
            assert_eq!(res.status_code(), 200);
            let body: FileEnvelope = serde_json::from_str(&res.text()).expect("show JSON");
            assert_eq!(body.file.original_name, filename);

            let res = request.get(&format!("/files/{file_uid}/content")).await;
            assert_eq!(res.status_code(), 200);
            assert_eq!(res.content_type(), content_type);
            assert_eq!(res.as_bytes().as_ref(), bytes);

            let res = request.delete(&format!("/files/{file_uid}")).await;
            assert_eq!(res.status_code(), 200);
            let deleted: MessageResponse = serde_json::from_str(&res.text()).expect("delete JSON");
            assert_eq!(deleted.message, "files-toast-deleted");

            let res = request.get(&format!("/files/{file_uid}/content")).await;
            assert_eq!(res.status_code(), 404);
        }

        let res = request
            .get(&format!("/projects/{project_uid}/folder"))
            .await;
        assert_eq!(res.status_code(), 200);
        let body: FolderResponse = serde_json::from_str(&res.text()).expect("folder JSON");
        assert_eq!(body.folder.uid, folder.uid.to_string());
        assert!(body.files.is_empty());
        assert_eq!(body.pagination.total_items, 0);
    })
    .await;
}

#[tokio::test]
#[serial]
async fn folder_list_is_paginated() {
    request::<App, _, _>(|request, ctx| async move {
        let project_uid = create_project(&request, "Paged Apollo").await;
        let project = projects::Model::find_by_uid(&ctx.db, project_uid.parse().expect("uid"))
            .await
            .expect("project");
        let folder = project
            .folder(&ctx.db)
            .await
            .expect("folder query")
            .expect("project folder");

        for name in ["one.png", "two.png", "three.png"] {
            file()
                .for_folder(&folder)
                .original_name(name)
                .create(&ctx.db)
                .await
                .expect("file");
        }

        let res = request
            .get(&format!(
                "/projects/{project_uid}/folder?page=1&page_size=2"
            ))
            .await;
        assert_eq!(res.status_code(), 200);
        let body: FolderResponse = serde_json::from_str(&res.text()).expect("folder JSON");
        assert_eq!(body.files.len(), 2);
        assert_eq!(body.pagination.total_items, 3);
        assert_eq!(body.pagination.total_pages, 2);
    })
    .await;
}

#[tokio::test]
#[serial]
async fn rejects_missing_multiple_empty_and_unsupported_uploads() {
    request::<App, _, _>(|request, _ctx| async move {
        let project_uid = create_project(&request, "Validation Apollo").await;
        let url = format!("/projects/{project_uid}/folder/files");

        let res = request
            .post(&url)
            .multipart(MultipartForm::new().add_text("note", "not a file"))
            .await;
        assert_eq!(res.status_code(), 422);
        let errors: ValidationErrors = serde_json::from_str(&res.text()).expect("error JSON");
        assert!(errors
            .errors
            .iter()
            .any(|error| error.field == "file" && error.code == "required"));

        let res = request
            .post(&url)
            .multipart(
                MultipartForm::new()
                    .add_part("file", Part::bytes(SAMPLE_PNG).file_name("one.png"))
                    .add_part("file", Part::bytes(SAMPLE_PNG).file_name("two.png")),
            )
            .await;
        assert_eq!(res.status_code(), 422);
        let errors: ValidationErrors = serde_json::from_str(&res.text()).expect("error JSON");
        assert!(errors
            .errors
            .iter()
            .any(|error| error.field == "file" && error.code == "multiple"));

        let res = request
            .post(&url)
            .multipart(upload_form(b"", "empty.png", "image/png"))
            .await;
        assert_eq!(res.status_code(), 422);
        let errors: ValidationErrors = serde_json::from_str(&res.text()).expect("error JSON");
        assert!(errors
            .errors
            .iter()
            .any(|error| error.field == "file" && error.code == "empty"));

        let res = request
            .post(&url)
            .multipart(upload_form(b"not media", "notes.txt", "text/plain"))
            .await;
        assert_eq!(res.status_code(), 422);
        let errors: ValidationErrors = serde_json::from_str(&res.text()).expect("error JSON");
        assert!(errors
            .errors
            .iter()
            .any(|error| error.field == "file" && error.code == "unsupported_type"));
    })
    .await;
}

#[tokio::test]
#[serial]
async fn files_outside_the_default_organization_are_not_visible() {
    request::<App, _, _>(|request, ctx| async move {
        let other_organization = organization()
            .name("Other Studio")
            .create(&ctx.db)
            .await
            .expect("other organization");
        let project = project()
            .for_organization(&other_organization)
            .create(&ctx.db)
            .await
            .expect("project");
        let folder = project
            .folder(&ctx.db)
            .await
            .expect("folder query")
            .expect("project folder");
        let file = file()
            .for_folder(&folder)
            .create(&ctx.db)
            .await
            .expect("file metadata");
        let project_uid = project.uid;
        let file_uid = file.uid;

        let res = request
            .post(&format!("/projects/{project_uid}/folder/files"))
            .multipart(upload_form(SAMPLE_PNG, "sample.png", "image/png"))
            .await;
        assert_eq!(res.status_code(), 404);

        for res in [
            request
                .get(&format!("/projects/{project_uid}/folder"))
                .await,
            request.get(&format!("/files/{file_uid}")).await,
            request.get(&format!("/files/{file_uid}/content")).await,
            request.delete(&format!("/files/{file_uid}")).await,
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
async fn deleting_a_project_removes_its_files_and_blobs() {
    request::<App, _, _>(|request, ctx| async move {
        let project_uid = create_project(&request, "Doomed Apollo").await;
        let project = projects::Model::find_by_uid(&ctx.db, project_uid.parse().expect("uid"))
            .await
            .expect("project");
        let folder = project
            .folder(&ctx.db)
            .await
            .expect("folder query")
            .expect("project folder");

        let res = request
            .post(&format!("/projects/{project_uid}/folder/files"))
            .multipart(upload_form(SAMPLE_PNG, "sample.png", "image/png"))
            .await;
        assert_eq!(res.status_code(), 201);
        let created: FileMutationResponse = serde_json::from_str(&res.text()).expect("upload JSON");
        let file = files::Model::find_by_uid(&ctx.db, created.file.uid.parse().expect("file uid"))
            .await
            .expect("stored file");
        let storage_key = file.storage_key.clone();

        assert!(ctx
            .storage
            .exists(Path::new(&storage_key))
            .await
            .expect("storage lookup"));

        let res = request
            .delete(&format!("/projects/{project_uid}.json"))
            .await;
        assert_eq!(res.status_code(), 200);

        assert!(
            !ctx.storage
                .exists(Path::new(&storage_key))
                .await
                .expect("storage lookup"),
            "deleting a project should remove its stored blobs"
        );
        assert!(
            folders::Model::find_for_project(&ctx.db, folder.project_id)
                .await
                .is_err(),
            "the folder row should be gone"
        );
        assert!(
            files::Model::find_by_uid(&ctx.db, file.uid).await.is_err(),
            "the file row should be gone"
        );
    })
    .await;
}
