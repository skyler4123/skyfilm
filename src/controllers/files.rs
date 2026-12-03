use axum::body::Body;
use axum::http::header;
use loco_rs::prelude::*;

use crate::controllers::errors::model_error_response;
use crate::controllers::extractors::LocalUser;
use crate::dtos::common::{MessageResponse, Pagination};
use crate::dtos::files::{
    FileEnvelope, FileMutationResponse, FileSummary, FolderResponse, FolderSummary,
};
use crate::models::{files, folders, projects, users};

/// The project folder, with one page of its files.
#[debug_handler]
async fn folder(
    LocalUser(user): LocalUser,
    Path(uid): Path<Uuid>,
    Query(pagination): Query<query::PaginationQuery>,
    State(ctx): State<AppContext>,
) -> Result<Response> {
    let (_, folder) = match project_and_folder(&ctx, uid, &user).await {
        Ok(result) => result,
        Err(error) => return model_error_response(error),
    };

    let page = files::Model::list_for_folder(&ctx.db, folder.id, &pagination).await?;

    format::json(FolderResponse {
        folder: FolderSummary::from(&folder),
        files: page.page.iter().map(FileSummary::from).collect(),
        pagination: Pagination::from(page.meta),
    })
}

/// Accept one multipart file (`file`) into the project's folder.
#[debug_handler]
async fn upload(
    LocalUser(user): LocalUser,
    Path(uid): Path<Uuid>,
    State(ctx): State<AppContext>,
    mut multipart: Multipart,
) -> Result<Response> {
    let (project, folder) = match project_and_folder(&ctx, uid, &user).await {
        Ok(result) => result,
        Err(error) => return model_error_response(error),
    };

    let upload = match read_upload(&mut multipart).await {
        Ok(Some(upload)) => upload,
        Ok(None) => {
            return model_error_response(crate::models::field_error("file", "required"));
        }
        Err(ReadUploadError::Validation(error)) => return model_error_response(error),
        Err(ReadUploadError::BadRequest(message)) => return Err(Error::BadRequest(message)),
    };

    match files::Model::create_from_upload(&ctx.db, &ctx.storage, &project, &folder, upload).await {
        Ok(file) => format::render().status(201).json(FileMutationResponse {
            message: "files-toast-uploaded".to_string(),
            file: FileSummary::from(&file),
        }),
        Err(error) => model_error_response(error),
    }
}

#[debug_handler]
async fn show(
    LocalUser(user): LocalUser,
    Path(uid): Path<Uuid>,
    State(ctx): State<AppContext>,
) -> Result<Response> {
    match files::Model::find_for_user(&ctx.db, uid, &user).await {
        Ok(file) => format::json(FileEnvelope {
            file: FileSummary::from(&file),
        }),
        Err(error) => model_error_response(error),
    }
}

/// Serve the stored attachment bytes.
#[debug_handler]
async fn content(
    LocalUser(user): LocalUser,
    Path(uid): Path<Uuid>,
    State(ctx): State<AppContext>,
) -> Result<Response> {
    match files::Model::content_for_user(&ctx.db, &ctx.storage, uid, &user).await {
        Ok((file, bytes)) => {
            let disposition = content_disposition(&file.original_name);
            Ok(format::render()
                .header(header::CONTENT_TYPE, file.content_type.as_str())
                .header(header::CONTENT_DISPOSITION, disposition.as_str())
                .header("x-content-type-options", "nosniff")
                .response()
                .body(Body::from(bytes))?)
        }
        Err(error) => model_error_response(error),
    }
}

#[debug_handler]
async fn destroy(
    LocalUser(user): LocalUser,
    Path(uid): Path<Uuid>,
    State(ctx): State<AppContext>,
) -> Result<Response> {
    match files::Model::delete_for_user(&ctx.db, &ctx.storage, uid, &user).await {
        Ok(()) => format::json(MessageResponse {
            message: "files-toast-deleted".to_string(),
        }),
        Err(error) => model_error_response(error),
    }
}

/// Resolve the visible project and its root folder.
async fn project_and_folder(
    ctx: &AppContext,
    project_uid: Uuid,
    user: &users::Model,
) -> ModelResult<(projects::Model, folders::Model)> {
    let project = projects::Model::find_for_user(&ctx.db, project_uid, user).await?;
    let folder = project
        .folder(&ctx.db)
        .await?
        .ok_or(ModelError::EntityNotFound)?;
    Ok((project, folder))
}

enum ReadUploadError {
    BadRequest(String),
    Validation(ModelError),
}

/// Read exactly one file part named `file`.
async fn read_upload(
    multipart: &mut Multipart,
) -> std::result::Result<Option<files::FileUpload>, ReadUploadError> {
    let mut upload = None;

    while let Some(field) = multipart
        .next_field()
        .await
        .map_err(|error| ReadUploadError::BadRequest(error.to_string()))?
    {
        if field.name() != Some("file") {
            continue;
        }

        let Some(original_name) = field.file_name().map(str::to_string) else {
            return Err(ReadUploadError::Validation(crate::models::field_error(
                "file", "required",
            )));
        };
        if upload.is_some() {
            return Err(ReadUploadError::Validation(crate::models::field_error(
                "file", "multiple",
            )));
        }

        let content_type = field.content_type().map(str::to_string);
        let bytes = field
            .bytes()
            .await
            .map_err(|error| ReadUploadError::BadRequest(error.to_string()))?;
        upload = Some(files::FileUpload {
            original_name,
            content_type,
            bytes,
        });
    }

    Ok(upload)
}

fn content_disposition(original_name: &str) -> String {
    let filename: String = original_name
        .chars()
        .map(|ch| {
            if ch.is_ascii_graphic() && ch != '"' && ch != '\\' {
                ch
            } else {
                '_'
            }
        })
        .collect();
    let filename = if filename.is_empty() {
        "file".to_string()
    } else {
        filename
    };
    format!("inline; filename=\"{filename}\"")
}

pub fn routes() -> Routes {
    Routes::new()
        .add("/projects/{uid}/folder", get(folder))
        .add("/projects/{uid}/folder/files", post(upload))
        .add("/files/{uid}", get(show).delete(destroy))
        .add("/files/{uid}/content", get(content))
}
