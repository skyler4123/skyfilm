use std::path::Path;

use axum_test::multipart::{MultipartForm, Part};
use axum_test::TestServer;
use loco_rs::testing::prelude::*;
use serial_test::serial;
use skyfilm::app::App;
use skyfilm::dtos::common::{MessageResponse, ValidationErrors};
use skyfilm::dtos::files::{FileEnvelope, FilesMutationResponse, FolderContentsResponse};
use skyfilm::dtos::projects::ProjectMutationResponse;
use skyfilm::models::{files, folders, projects};

use crate::factories::prelude::*;

const SAMPLE_PNG: &[u8] = include_bytes!("../../sample/image/sample.png");
const SAMPLE_JPG: &[u8] = include_bytes!("../../sample/image/sample.jpg");
const SAMPLE_WEBP: &[u8] = include_bytes!("../../sample/image/sample.webp");
const SAMPLE_MP3: &[u8] = include_bytes!("../../sample/audio/sample.mp3");
const SAMPLE_MP4: &[u8] = include_bytes!("../../sample/video/sample.mp4");

fn upload_form(files: &[(&'static [u8], &str, &str)]) -> MultipartForm {
    let mut form = MultipartForm::new();
    for (bytes, filename, content_type) in files {
        form = form.add_part(
            "file",
            Part::bytes(*bytes)
                .file_name(filename)
                .mime_type(content_type),
        );
    }
    form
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
            .expect("creating a project must create its root folder");
        assert_eq!(folder.name, folders::DEFAULT_NAME);

        let files_url = format!("/projects/{project_uid}/assets/{}/files", folder.uid);
        let res = request
            .post(&files_url)
            .multipart(upload_form(&[
                (SAMPLE_PNG, "sample.png", "image/png"),
                (SAMPLE_JPG, "sample.jpg", "image/jpeg"),
                (SAMPLE_JPG, "sample.jpeg", "image/jpeg"),
                (SAMPLE_WEBP, "sample.webp", "image/webp"),
                (SAMPLE_MP3, "sample.mp3", "audio/mpeg"),
                (SAMPLE_MP4, "sample.mp4", "video/mp4"),
            ]))
            .await;
        assert_eq!(res.status_code(), 201);
        let created: FilesMutationResponse =
            serde_json::from_str(&res.text()).expect("upload JSON");
        assert_eq!(created.message, "files-toast-uploaded");
        assert_eq!(created.files.len(), 6);

        let expected = [
            ("sample.png", "image/png", "image", Some(380), Some(320)),
            ("sample.jpg", "image/jpeg", "image", Some(320), Some(180)),
            ("sample.jpeg", "image/jpeg", "image", Some(320), Some(180)),
            ("sample.webp", "image/webp", "image", Some(320), Some(180)),
            ("sample.mp3", "audio/mpeg", "audio", None, None),
            ("sample.mp4", "video/mp4", "video", Some(1760), Some(642)),
        ];

        for (file, (filename, content_type, kind, width, height)) in
            created.files.iter().zip(expected)
        {
            assert_eq!(file.original_name, filename);
            assert_eq!(file.content_type, content_type);
            assert_eq!(file.kind, kind);
            assert_eq!(file.width, width);
            assert_eq!(file.height, height);
            assert_eq!(file.checksum.len(), 64);
        }

        for file in &created.files {
            let file_uid = &file.uid;

            let res = request.get(&format!("/files/{file_uid}")).await;
            assert_eq!(res.status_code(), 200);
            let body: FileEnvelope = serde_json::from_str(&res.text()).expect("show JSON");
            assert_eq!(body.file.original_name, file.original_name);
            assert_eq!(body.file.width, file.width);
            assert_eq!(body.file.height, file.height);

            let res = request.get(&format!("/files/{file_uid}/content")).await;
            assert_eq!(res.status_code(), 200);
            assert_eq!(res.content_type(), file.content_type);
            assert!(!res.as_bytes().is_empty());

            let res = request.delete(&format!("/files/{file_uid}")).await;
            assert_eq!(res.status_code(), 200);
            let deleted: MessageResponse = serde_json::from_str(&res.text()).expect("delete JSON");
            assert_eq!(deleted.message, "files-toast-deleted");

            let res = request.get(&format!("/files/{file_uid}/content")).await;
            assert_eq!(res.status_code(), 404);
        }

        let res = request
            .get(&format!("/projects/{project_uid}/assets"))
            .await;
        assert_eq!(res.status_code(), 200);
        let body: FolderContentsResponse = serde_json::from_str(&res.text()).expect("folder JSON");
        assert_eq!(body.folder.uid, folder.uid.to_string());
        assert_eq!(body.project.uid, project_uid);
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
                "/projects/{project_uid}/assets?page=1&page_size=2"
            ))
            .await;
        assert_eq!(res.status_code(), 200);
        let body: FolderContentsResponse = serde_json::from_str(&res.text()).expect("folder JSON");
        assert_eq!(body.files.len(), 2);
        assert_eq!(body.pagination.total_items, 3);
        assert_eq!(body.pagination.total_pages, 2);
    })
    .await;
}

#[tokio::test]
#[serial]
async fn rejects_missing_empty_and_unsupported_uploads() {
    request::<App, _, _>(|request, ctx| async move {
        let project_uid = create_project(&request, "Validation Apollo").await;
        let project = projects::Model::find_by_uid(&ctx.db, project_uid.parse().expect("uid"))
            .await
            .expect("project");
        let folder = project
            .folder(&ctx.db)
            .await
            .expect("folder query")
            .expect("project folder");
        let url = format!("/projects/{project_uid}/assets/{}/files", folder.uid);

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
            .multipart(upload_form(&[(b"", "empty.png", "image/png")]))
            .await;
        assert_eq!(res.status_code(), 422);
        let errors: ValidationErrors = serde_json::from_str(&res.text()).expect("error JSON");
        assert!(errors
            .errors
            .iter()
            .any(|error| error.field == "file" && error.code == "empty"));

        let res = request
            .post(&url)
            .multipart(upload_form(&[(b"not media", "notes.txt", "text/plain")]))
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
            .post(&format!(
                "/projects/{project_uid}/assets/{}/files",
                folder.uid
            ))
            .multipart(upload_form(&[(SAMPLE_PNG, "sample.png", "image/png")]))
            .await;
        assert_eq!(res.status_code(), 404);

        for res in [
            request
                .get(&format!("/projects/{project_uid}/assets"))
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
async fn deleting_a_project_removes_nested_files_and_blobs() {
    request::<App, _, _>(|request, ctx| async move {
        let project_uid = create_project(&request, "Doomed Apollo").await;
        let project = projects::Model::find_by_uid(&ctx.db, project_uid.parse().expect("uid"))
            .await
            .expect("project");
        let root = project
            .folder(&ctx.db)
            .await
            .expect("folder query")
            .expect("project folder");
        let nested = folders::Model::create_child(
            &ctx.db,
            &project,
            &root,
            &folders::FolderParams {
                name: "Nested".to_string(),
            },
        )
        .await
        .expect("nested folder");

        let res = request
            .post(&format!(
                "/projects/{project_uid}/assets/{}/files",
                nested.uid
            ))
            .multipart(upload_form(&[(SAMPLE_PNG, "sample.png", "image/png")]))
            .await;
        assert_eq!(res.status_code(), 201);
        let created: FilesMutationResponse =
            serde_json::from_str(&res.text()).expect("upload JSON");
        let file =
            files::Model::find_by_uid(&ctx.db, created.files[0].uid.parse().expect("file uid"))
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
            "deleting a project should remove blobs in nested folders"
        );
        assert!(
            folders::Model::find_for_project(&ctx.db, root.project_id)
                .await
                .is_err(),
            "the root folder row should be gone"
        );
        assert!(
            files::Model::find_by_uid(&ctx.db, file.uid).await.is_err(),
            "the file row should be gone"
        );
    })
    .await;
}
