use loco_rs::testing::prelude::*;
use sea_orm::{ColumnTrait, EntityTrait, QueryFilter};
use serial_test::serial;
use skyfilm::app::App;
use skyfilm::dtos::library::{
    AudioTrackMutationResponse, CharacterMutationResponse, ImageMutationResponse, LibraryResponse,
    LocationMutationResponse,
};

use crate::factories::prelude::*;

#[tokio::test]
#[serial]
async fn library_shell_and_json_are_shell_first() {
    request::<App, _, _>(|request, ctx| async move {
        let project = project()
            .name("Library Apollo")
            .create(&ctx.db)
            .await
            .expect("project");

        let res = request
            .get(&format!("/projects/{}/library", project.uid))
            .content_type("text/html")
            .await;
        assert_eq!(res.status_code(), 200);
        let text = res.text();
        assert!(text.contains(r#"data-controller="library--index""#));
        assert!(text.contains(r#"data-testid="library-page""#));
        assert!(!text.contains("Red-Haired Woman"));

        let res = request
            .get(&format!("/projects/{}/library.json", project.uid))
            .await;
        assert_eq!(res.status_code(), 200);
        let body: LibraryResponse = serde_json::from_str(&res.text()).expect("library JSON");
        assert_eq!(body.project.name, "Library Apollo");
        assert_eq!(body.folders.characters.name, "Characters");
        assert_eq!(body.folders.locations.name, "Locations");
        assert_eq!(body.folders.images.name, "Images");
        assert_eq!(body.folders.audio_tracks.name, "Audio");
        assert!(body.characters.is_empty());
        assert!(body.locations.is_empty());
        assert!(body.images.is_empty());
        assert!(body.audio_tracks.is_empty());
    })
    .await;
}

#[tokio::test]
#[serial]
async fn library_crud_round_trips_each_concept() {
    request::<App, _, _>(|request, ctx| async move {
        let project = project().create(&ctx.db).await.expect("project");
        let image_file = file()
            .for_project(&project)
            .kind("image")
            .create(&ctx.db)
            .await
            .expect("image file");
        let audio_file = file()
            .for_project(&project)
            .kind("audio")
            .content_type("audio/mpeg")
            .create(&ctx.db)
            .await
            .expect("audio file");

        let res = request
            .post(&format!("/projects/{}/library/characters", project.uid))
            .json(&serde_json::json!({
                "name": "Red-Haired Woman",
                "prompt": "red-haired woman in elegant attire",
                "voice_notes": "soft",
                "ref_file_uid": image_file.uid,
            }))
            .await;
        assert_eq!(res.status_code(), 201);
        let body: CharacterMutationResponse =
            serde_json::from_str(&res.text()).expect("character response");
        assert_eq!(body.character.slug, "red_haired_woman");
        assert_eq!(
            body.character
                .ref_file
                .as_ref()
                .map(|file| file.uid.clone()),
            Some(image_file.uid.to_string())
        );
        let character_uid = body.character.uid;

        let res = request
            .patch(&format!(
                "/projects/{}/library/characters/{character_uid}",
                project.uid
            ))
            .json(&serde_json::json!({
                "name": "Red-Haired Woman",
                "prompt": "woman in armor",
                "voice_notes": "steady",
            }))
            .await;
        assert_eq!(res.status_code(), 200);
        let body: CharacterMutationResponse =
            serde_json::from_str(&res.text()).expect("character update");
        assert_eq!(body.character.prompt, "woman in armor");
        assert!(body.character.ref_file.is_none());

        let res = request
            .post(&format!("/projects/{}/library/locations", project.uid))
            .json(&serde_json::json!({
                "name": "Muted Green Forest",
                "prompt": "muted green forest",
                "lighting_notes": "low key",
                "ref_file_uid": image_file.uid,
                "ambience_file_uid": audio_file.uid,
            }))
            .await;
        assert_eq!(res.status_code(), 201);
        let body: LocationMutationResponse =
            serde_json::from_str(&res.text()).expect("location response");
        assert_eq!(body.location.slug, "muted_green_forest");
        assert!(body.location.ref_file.is_some());
        assert!(body.location.ambience_file.is_some());

        let res = request
            .post(&format!("/projects/{}/library/images", project.uid))
            .json(&serde_json::json!({
                "name": "Forest plate",
                "file_uid": image_file.uid,
                "prompt_hint": "wide establishing shot",
            }))
            .await;
        assert_eq!(res.status_code(), 201);
        let body: ImageMutationResponse =
            serde_json::from_str(&res.text()).expect("image response");
        assert_eq!(body.image.name, "Forest plate");
        assert!(body.image.file.is_some());

        let res = request
            .post(&format!("/projects/{}/library/audio_tracks", project.uid))
            .json(&serde_json::json!({
                "name": "Forest ambience",
                "file_uid": audio_file.uid,
                "transcript": "wind through leaves",
            }))
            .await;
        assert_eq!(res.status_code(), 201);
        let body: AudioTrackMutationResponse =
            serde_json::from_str(&res.text()).expect("audio response");
        assert_eq!(body.audio_track.name, "Forest ambience");
        assert!(body.audio_track.file.is_some());

        let res = request
            .get(&format!("/projects/{}/library.json", project.uid))
            .await;
        let body: LibraryResponse = serde_json::from_str(&res.text()).expect("library JSON");
        assert_eq!(body.characters.len(), 1);
        assert_eq!(body.locations.len(), 1);
        assert_eq!(body.images.len(), 1);
        assert_eq!(body.audio_tracks.len(), 1);

        let res = request
            .delete(&format!(
                "/projects/{}/library/characters/{character_uid}",
                project.uid
            ))
            .await;
        assert_eq!(res.status_code(), 200);
    })
    .await;
}

#[tokio::test]
#[serial]
async fn library_rejects_wrong_media_and_cross_project_files() {
    request::<App, _, _>(|request, ctx| async move {
        let project = project().create(&ctx.db).await.expect("project");
        let other = crate::factories::projects::project()
            .create(&ctx.db)
            .await
            .expect("other project");
        let other_file = file()
            .for_project(&other)
            .kind("image")
            .create(&ctx.db)
            .await
            .expect("other file");
        let audio_file = file()
            .for_project(&project)
            .kind("audio")
            .content_type("audio/mpeg")
            .create(&ctx.db)
            .await
            .expect("audio file");

        let res = request
            .post(&format!("/projects/{}/library/characters", project.uid))
            .json(&serde_json::json!({
                "name": "Wrong",
                "ref_file_uid": other_file.uid,
            }))
            .await;
        assert_eq!(res.status_code(), 404);

        let res = request
            .post(&format!("/projects/{}/library/characters", project.uid))
            .json(&serde_json::json!({
                "name": "Wrong kind",
                "ref_file_uid": audio_file.uid,
            }))
            .await;
        assert_eq!(res.status_code(), 422);
    })
    .await;
}

#[tokio::test]
#[serial]
async fn library_delete_rejects_records_used_by_a_scene_pool() {
    request::<App, _, _>(|request, ctx| async move {
        let project = project().create(&ctx.db).await.expect("project");
        let scene = scene()
            .for_project(&project)
            .create(&ctx.db)
            .await
            .expect("scene");
        let scene_version = scene_version()
            .for_scene(&scene)
            .create(&ctx.db)
            .await
            .expect("scene version");
        let character = character()
            .for_project(&project)
            .name("Pooled Character")
            .create(&ctx.db)
            .await
            .expect("character");
        skyfilm::models::scene_version_characters::Model::add(
            &ctx.db,
            &scene_version,
            &character,
            Some("a"),
            None,
            None,
        )
        .await
        .expect("pool character");

        let res = request
            .delete(&format!(
                "/projects/{}/library/characters/{}",
                project.uid, character.uid
            ))
            .await;
        assert_eq!(res.status_code(), 422);
        let body: skyfilm::dtos::common::ValidationErrors =
            serde_json::from_str(&res.text()).expect("validation JSON");
        assert!(body.errors.iter().any(|error| error.code == "in_use"));

        let pool = skyfilm::models::scene_version_characters::Entity::find()
            .filter(
                skyfilm::models::scene_version_characters::Column::SceneVersionId
                    .eq(scene_version.id),
            )
            .one(&ctx.db)
            .await
            .expect("pool query")
            .expect("pool row");
        pool.remove(&ctx.db).await.expect("remove pool member");

        let res = request
            .delete(&format!(
                "/projects/{}/library/characters/{}",
                project.uid, character.uid
            ))
            .await;
        assert_eq!(res.status_code(), 200);
    })
    .await;
}
