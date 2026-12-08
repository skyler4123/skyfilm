use loco_rs::testing::prelude::*;
use sea_orm::{ColumnTrait, EntityTrait, QueryFilter};
use serial_test::serial;
use skyfilm::app::App;
use skyfilm::dtos::scene_versions::{
    SceneVersionEnvelope, SceneVersionMutationResponse, SpawnShotVersionsResponse,
};

use crate::factories::prelude::*;

#[tokio::test]
#[serial]
async fn scene_version_pool_crud_and_spawn() {
    request::<App, _, _>(|request, ctx| async move {
        let project = project().create(&ctx.db).await.expect("project");
        let scene = scene()
            .for_project(&project)
            .create(&ctx.db)
            .await
            .expect("scene");
        let character = character()
            .for_project(&project)
            .name("Red-Haired Woman")
            .prompt("red-haired woman")
            .create(&ctx.db)
            .await
            .expect("character");
        let location = location()
            .for_project(&project)
            .name("Muted Forest")
            .prompt("muted green forest")
            .create(&ctx.db)
            .await
            .expect("location");
        let image = image()
            .for_project(&project)
            .name("Forest plate")
            .create(&ctx.db)
            .await
            .expect("image");
        let audio = audio_track()
            .for_project(&project)
            .name("Forest ambience")
            .create(&ctx.db)
            .await
            .expect("audio");

        let res = request
            .post(&format!(
                "/projects/{}/scenes/{}/versions",
                project.uid, scene.uid
            ))
            .json(&serde_json::json!({
                "title": "First pass",
                "shared_prompt": "cinematic lighting",
                "default_adapter_key": "comfyui",
            }))
            .await;
        assert_eq!(res.status_code(), 201);
        let body: SceneVersionMutationResponse =
            serde_json::from_str(&res.text()).expect("scene version response");
        let version_uid = body.scene_version.uid;
        let version_uuid = uuid::Uuid::parse_str(&version_uid).expect("scene version uid");
        assert_eq!(body.scene_version.version_number, 1);
        assert_eq!(body.scene_version.shared_prompt, "cinematic lighting");

        let base = format!(
            "/projects/{}/scenes/{}/versions/{version_uid}",
            project.uid, scene.uid
        );
        let res = request
            .post(&format!("{base}/characters"))
            .json(&serde_json::json!({
                "character_uid": character.uid,
                "alias": "a",
                "prompt_override": "woman in armor",
            }))
            .await;
        assert_eq!(res.status_code(), 200);
        let body: SceneVersionMutationResponse =
            serde_json::from_str(&res.text()).expect("character pool response");
        assert_eq!(body.scene_version.characters.len(), 1);
        assert_eq!(body.scene_version.characters[0].alias, "a");
        assert_eq!(
            body.scene_version.characters[0].prompt_override.as_deref(),
            Some("woman in armor")
        );

        let res = request
            .post(&format!("{base}/locations"))
            .json(&serde_json::json!({
                "location_uid": location.uid,
                "is_primary": true,
            }))
            .await;
        assert_eq!(res.status_code(), 200);
        let body: SceneVersionMutationResponse =
            serde_json::from_str(&res.text()).expect("location pool response");
        assert_eq!(body.scene_version.locations.len(), 1);
        assert!(body.scene_version.locations[0].is_primary);

        let res = request
            .post(&format!("{base}/images"))
            .json(&serde_json::json!({ "image_uid": image.uid }))
            .await;
        assert_eq!(res.status_code(), 200);
        let res = request
            .post(&format!("{base}/audio_tracks"))
            .json(&serde_json::json!({ "audio_track_uid": audio.uid }))
            .await;
        assert_eq!(res.status_code(), 200);

        let res = request.get(&base).await;
        assert_eq!(res.status_code(), 200);
        let body: SceneVersionEnvelope =
            serde_json::from_str(&res.text()).expect("scene version detail");
        assert_eq!(body.scene_version.characters.len(), 1);
        assert_eq!(body.scene_version.locations.len(), 1);
        assert_eq!(body.scene_version.images.len(), 1);
        assert_eq!(body.scene_version.audio_tracks.len(), 1);

        let shot = shot()
            .for_scene(&scene)
            .code("SH-001-A")
            .create(&ctx.db)
            .await
            .expect("shot");
        let _ = shot_version()
            .for_shot(&shot)
            .with_scene_version(
                &skyfilm::models::scene_versions::Model::find_by_uid(&ctx.db, version_uuid)
                    .await
                    .expect("scene version"),
            )
            .create(&ctx.db)
            .await
            .expect("shot version");

        let res = request
            .post(&format!("{base}/spawn"))
            .json(&serde_json::json!({}))
            .await;
        assert_eq!(res.status_code(), 200);
        let body: SpawnShotVersionsResponse =
            serde_json::from_str(&res.text()).expect("spawn response");
        assert_eq!(body.created.len(), 1);
        assert!(body.skipped.is_empty());

        let spawned = skyfilm::models::shot_versions::Entity::find()
            .filter(
                skyfilm::models::shot_versions::Column::Uid
                    .eq(uuid::Uuid::parse_str(&body.created[0]).expect("uid")),
            )
            .one(&ctx.db)
            .await
            .expect("spawned query")
            .expect("spawned version");
        assert_eq!(
            spawned.scene_version_id,
            Some(
                skyfilm::models::scene_versions::Model::find_by_uid(&ctx.db, version_uuid)
                    .await
                    .expect("scene version")
                    .id
            )
        );
        let bindings = spawned.character_bindings(&ctx.db).await.expect("bindings");
        assert_eq!(bindings.len(), 1);
        assert_eq!(bindings[0].binding.slot_key, "char.a");
    })
    .await;
}
