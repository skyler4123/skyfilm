use axum::body::Body;
use axum::http::header;
use loco_rs::prelude::*;

use crate::controllers::errors::model_error_response;
use crate::controllers::extractors::LocalUser;
use crate::dtos::common::MessageResponse;
use crate::dtos::files::{FileEnvelope, FileSummary};
use crate::models::files;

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
        .add("/files/{uid}", get(show).delete(destroy))
        .add("/files/{uid}/content", get(content))
}
