use loco_rs::prelude::*;
use serde::Deserialize;

use crate::controllers::errors::model_error_response;
use crate::controllers::extractors::LocalUser;
use crate::dtos::common::Pagination;
use crate::dtos::files::{
    FileSummary, FilesMutationResponse, FolderContentsResponse, FolderMutationResponse,
    FolderSummary, ProjectRef,
};
use crate::dtos::projects::{ProjectCounts, ProjectListItem, ProjectsResponse};
use crate::models::{files, folders, projects, users};

/// The Shell-First project chooser for the Assets sidebar item.
#[debug_handler]
async fn index(
    Format(respond_to): Format,
    LocalUser(user): LocalUser,
    ViewEngine(v): ViewEngine<TeraView>,
    Query(list_query): Query<projects::ProjectsListQuery>,
    State(ctx): State<AppContext>,
) -> Result<Response> {
    if matches!(&respond_to, RespondTo::Json) {
        let result = match projects::Model::list_for_user(&ctx.db, &user, &list_query).await {
            Ok(result) => result,
            Err(error) => return model_error_response(error),
        };

        return format::json(ProjectsResponse {
            projects: result.items.iter().map(ProjectListItem::from).collect(),
            pagination: Pagination::from(result.meta),
            counts: ProjectCounts::from(result.counts),
        });
    }

    format::render().view(
        &v,
        "assets/index.html",
        data!({
            "locale": "en-US",
            "active_nav": "assets",
            "json_url": "/assets.json",
            "assets_url_template": "/projects/{uid}/assets",
            "projects_url": "/projects",
            "login_url": "/login?return_to=/assets",
        }),
    )
}

/// Query parameters for a folder's JSON listing.
#[derive(Debug, Default, Deserialize)]
struct FolderContentsQuery {
    #[serde(flatten)]
    pagination: query::PaginationQuery,
    /// `image`, `audio`, or `video`.
    kind: Option<String>,
}

/// A project's root folder, as HTML or JSON.
#[debug_handler]
async fn project_folder(
    Format(respond_to): Format,
    LocalUser(user): LocalUser,
    Path(project_uid): Path<Uuid>,
    Query(contents_query): Query<FolderContentsQuery>,
    ViewEngine(v): ViewEngine<TeraView>,
    State(ctx): State<AppContext>,
) -> Result<Response> {
    let project = match resolve_project(&ctx, project_uid, &user).await {
        Ok(project) => project,
        Err(error) => return model_error_response(error),
    };
    let folder = match folders::Model::find_for_project(&ctx.db, project.id).await {
        Ok(folder) => folder,
        Err(error) => return model_error_response(error),
    };

    if matches!(&respond_to, RespondTo::Json) {
        return folder_json(
            &ctx,
            &project,
            &folder,
            contents_query.kind.as_deref(),
            &contents_query.pagination,
        )
        .await;
    }

    render_folder_shell(
        &v,
        &project,
        format!("/projects/{}/assets.json", project.uid),
    )
}

/// A nested folder inside a project, as HTML or JSON.
#[debug_handler]
async fn folder(
    Format(respond_to): Format,
    LocalUser(user): LocalUser,
    Path((project_uid, folder_uid)): Path<(Uuid, Uuid)>,
    Query(contents_query): Query<FolderContentsQuery>,
    ViewEngine(v): ViewEngine<TeraView>,
    State(ctx): State<AppContext>,
) -> Result<Response> {
    let project = match resolve_project(&ctx, project_uid, &user).await {
        Ok(project) => project,
        Err(error) => return model_error_response(error),
    };
    let folder = match resolve_folder(&ctx, &project, folder_uid).await {
        Ok(folder) => folder,
        Err(error) => return model_error_response(error),
    };

    if matches!(&respond_to, RespondTo::Json) {
        return folder_json(
            &ctx,
            &project,
            &folder,
            contents_query.kind.as_deref(),
            &contents_query.pagination,
        )
        .await;
    }

    render_folder_shell(
        &v,
        &project,
        format!("/projects/{}/assets/{}.json", project.uid, folder.uid),
    )
}

#[debug_handler]
async fn create_folder(
    LocalUser(user): LocalUser,
    Path((project_uid, folder_uid)): Path<(Uuid, Uuid)>,
    State(ctx): State<AppContext>,
    Json(params): Json<folders::FolderParams>,
) -> Result<Response> {
    let project = match resolve_project(&ctx, project_uid, &user).await {
        Ok(project) => project,
        Err(error) => return model_error_response(error),
    };
    let parent = match resolve_folder(&ctx, &project, folder_uid).await {
        Ok(folder) => folder,
        Err(error) => return model_error_response(error),
    };

    match folders::Model::create_child(&ctx.db, &project, &parent, &params).await {
        Ok(folder) => format::render().status(201).json(FolderMutationResponse {
            message: "assets-toast-folder-created".to_string(),
            folder: FolderSummary::from(&folder),
        }),
        Err(error) => model_error_response(error),
    }
}

/// Accept one or more multipart file parts named `file`.
#[debug_handler]
async fn upload(
    LocalUser(user): LocalUser,
    Path((project_uid, folder_uid)): Path<(Uuid, Uuid)>,
    State(ctx): State<AppContext>,
    mut multipart: Multipart,
) -> Result<Response> {
    let project = match resolve_project(&ctx, project_uid, &user).await {
        Ok(project) => project,
        Err(error) => return model_error_response(error),
    };
    let folder = match resolve_folder(&ctx, &project, folder_uid).await {
        Ok(folder) => folder,
        Err(error) => return model_error_response(error),
    };

    let uploads = match read_uploads(&mut multipart).await {
        Ok(uploads) => uploads,
        Err(ReadUploadError::Validation(error)) => return model_error_response(error),
        Err(ReadUploadError::BadRequest(message)) => return Err(Error::BadRequest(message)),
    };

    match files::Model::create_from_uploads(&ctx.db, &ctx.storage, &project, &folder, uploads).await
    {
        Ok(files) => format::render().status(201).json(FilesMutationResponse {
            message: "files-toast-uploaded".to_string(),
            files: files.iter().map(FileSummary::from).collect(),
        }),
        Err(error) => model_error_response(error),
    }
}

async fn folder_json(
    ctx: &AppContext,
    project: &projects::Model,
    folder: &folders::Model,
    kind: Option<&str>,
    pagination: &query::PaginationQuery,
) -> Result<Response> {
    let page = match files::Model::list_for_folder(&ctx.db, folder.id, kind, pagination).await {
        Ok(page) => page,
        Err(error) => return model_error_response(error),
    };
    let children = folder.children(&ctx.db).await?;
    let breadcrumb = folder.breadcrumb(&ctx.db).await?;

    format::json(FolderContentsResponse {
        project: ProjectRef::from(project),
        folder: FolderSummary::from(folder),
        breadcrumb: breadcrumb.iter().map(FolderSummary::from).collect(),
        folders: children.iter().map(FolderSummary::from).collect(),
        files: page.page.iter().map(FileSummary::from).collect(),
        pagination: Pagination::from(page.meta),
    })
}

fn render_folder_shell(
    v: &TeraView,
    project: &projects::Model,
    json_url: String,
) -> Result<Response> {
    let project_uid = project.uid;
    format::render().view(
        v,
        "assets/folder.html",
        data!({
            "locale": "en-US",
            "active_nav": "assets",
            "project_uid": project_uid.to_string(),
            "json_url": json_url,
            "folder_url_template": format!("/projects/{project_uid}/assets/{{folder_uid}}"),
            "files_url_template": format!("/projects/{project_uid}/assets/{{folder_uid}}/files"),
            "folders_url_template": format!("/projects/{project_uid}/assets/{{folder_uid}}/folders"),
            "project_assets_url": format!("/projects/{project_uid}/assets"),
            "assets_url": "/assets",
            "login_url": "/login?return_to=/assets",
        }),
    )
}

async fn resolve_project(
    ctx: &AppContext,
    project_uid: Uuid,
    user: &users::Model,
) -> ModelResult<projects::Model> {
    projects::Model::find_for_user(&ctx.db, project_uid, user).await
}

async fn resolve_folder(
    ctx: &AppContext,
    project: &projects::Model,
    folder_uid: Uuid,
) -> ModelResult<folders::Model> {
    folders::Model::find_in_project(&ctx.db, project.id, folder_uid).await
}

enum ReadUploadError {
    BadRequest(String),
    Validation(ModelError),
}

/// Read every file part named `file`, preserving request order.
async fn read_uploads(
    multipart: &mut Multipart,
) -> std::result::Result<Vec<files::FileUpload>, ReadUploadError> {
    let mut uploads = Vec::new();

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

        let content_type = field.content_type().map(str::to_string);
        let bytes = field
            .bytes()
            .await
            .map_err(|error| ReadUploadError::BadRequest(error.to_string()))?;
        uploads.push(files::FileUpload {
            original_name,
            content_type,
            bytes,
        });
    }

    if uploads.is_empty() {
        return Err(ReadUploadError::Validation(crate::models::field_error(
            "file", "required",
        )));
    }

    Ok(uploads)
}

pub fn routes() -> Routes {
    Routes::new()
        .add("/assets", get(index))
        .add("/projects/{project_uid}/assets", get(project_folder))
        .add("/projects/{project_uid}/assets/{folder_uid}", get(folder))
        .add(
            "/projects/{project_uid}/assets/{folder_uid}/folders",
            post(create_folder),
        )
        .add(
            "/projects/{project_uid}/assets/{folder_uid}/files",
            post(upload),
        )
}
