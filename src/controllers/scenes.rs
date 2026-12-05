use loco_rs::prelude::*;

use crate::controllers::extractors::LocalUser;
use crate::models::{projects, scenes};

/// Create a scene, its first shot, and the shot's first version.
///
/// This is a plain browser form action: success and validation errors both
/// redirect back to the project dashboard.
#[debug_handler]
async fn create(
    LocalUser(user): LocalUser,
    Path(project_uid): Path<Uuid>,
    State(ctx): State<AppContext>,
    Form(params): Form<scenes::SceneParams>,
) -> Result<Response> {
    let project = projects::Model::find_for_user(&ctx.db, project_uid, &user).await?;

    match scenes::Model::create_with_shot_and_version(&ctx.db, &project, &params).await {
        Ok((scene, _, _)) => {
            format::redirect(&format!("/projects/{}#scene-{}", project.uid, scene.uid))
        }
        Err(ModelError::Validation(_)) => {
            format::redirect(&format!("/projects/{}?error=1#new-scene", project.uid))
        }
        Err(error) => Err(error.into()),
    }
}

pub fn routes() -> Routes {
    Routes::new().add("/projects/{project_uid}/scenes", post(create))
}
