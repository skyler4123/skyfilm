# Scene pools, shot workflows, and ComfyUI sync

Skyfilm models production in three layers:

```text
Project library        SceneVersion pool             ShotVersion
characters     ─────►  scene_version_characters ───► shot_version_characters
locations      ─────►  scene_version_locations  ───► shot_version_locations
images         ─────►  scene_version_images     ───► shot_version_images
audio_tracks   ─────►  scene_version_audio_tracks ──► shot_version_audio_tracks
                              │
                              └── default workflow template
                                      │
                                      ▼
                              shot_version_workflows (1:1)
```

The library holds living, reusable records. A scene version pins the membership,
aliases, and scene-level overrides for one scene. Creating the next scene
version copies the previous pool and template; existing shot versions stay
pinned to the version they were created from. A shot version owns one workflow
artifact.

## Prompt resolution

`src/render/workflow_compiler.rs` resolves the prompt from the shot version:

1. `scene_versions.shared_prompt`
2. each bound character as `@alias(fragment)`
   - `shot_version_characters.prompt_override`
   - else `scene_version_characters.prompt_override`
   - else `characters.prompt`
3. the primary location as `Setting: … Lighting: …`
   - shot override, else scene override, else `locations.prompt`
4. `shot_versions.director_prompt`

Fragments are sanitized so parentheses cannot break the `@alias(...)` syntax.
Images, audio transcripts, voice notes, and prompt hints are not concatenated
into the visual prompt unless a future adapter explicitly opts in.

The result is stored in `shot_versions.compiled_prompt` when the version is
queued. Completed versions keep the workflow and output they rendered; library
edits do not rewrite them.

## Workflow artifact

`shot_version_workflows` is one row per shot version:

| Column | Meaning |
|---|---|
| `ui_workflow_json` | Optional ComfyUI Save/UI JSON: nodes, links, layout, widgets |
| `api_workflow_json` | Executable ComfyUI API JSON: `node_id -> {class_type, inputs}` |
| `bindings_json` | Versioned slot → node/input map |
| `adapter_key` | Renderer this workflow was created for |
| `origin` | `bundled`, `scene`, `synced`, or `manual` |
| `api_stale` | UI changed after the last API export |
| `workflow_hash` | SHA-256 of the stored API JSON |

The **API JSON is the execution source of truth**. The UI JSON exists so the
artist can re-open the graph in ComfyUI without losing layout and widgets.
Skyfilm never converts UI JSON to API JSON; export both files from ComfyUI.

### Bindings

`bindings_json` names only node paths, not domain records:

```json
{
  "version": 1,
  "slots": {
    "char.a": {
      "node": "40",
      "class_type": "LoadImage",
      "input": "image",
      "kind": "image",
      "managed": true
    },
    "prompt": {
      "node": "41",
      "input": "prompt",
      "kind": "prompt",
      "managed": true
    },
    "seed": {
      "node": "41",
      "input": "seed",
      "kind": "seed",
      "managed": true
    }
  }
}
```

The relational assignment lives in `shot_version_characters` (for `char.a`),
`shot_version_images`, and `shot_version_audio_tracks`. A slot with
`managed: false` is left exactly as the artist saved it.

When a workflow is synced, Skyfilm validates every declared slot: the node must
exist, the input must exist, and `class_type` must match when it is declared.
Broken bindings return a `422` with the node/input details.

## Routes

All routes are local and unauthenticated.

| Route | Response |
|---|---|
| `GET /projects/{p}/scenes/{s}/versions/{v}` | Shell-First scene pool page |
| `GET /projects/{p}/scenes/{s}/versions/{v}.json` | Scene version with pools |
| `POST /projects/{p}/scenes/{s}/versions` | Create the next scene version |
| `PATCH /projects/{p}/scenes/{s}/versions/{v}` | Update title/shared prompt |
| `POST .../versions/{v}/characters` | Add a character to the pool |
| `PATCH/DELETE .../versions/{v}/characters/{character_uid}` | Update/remove pool member |
| `POST .../versions/{v}/locations` | Add a location |
| `POST .../versions/{v}/images` | Add an image |
| `POST .../versions/{v}/audio_tracks` | Add an audio track |
| `POST .../versions/{v}/spawn` | Spawn new shot versions for the scene |
| `GET /projects/{p}/shots/{s}/versions/{v}/workflow` | Shell-First workflow page |
| `GET .../workflow` with JSON | Workflow summary |
| `GET .../workflow/export?format=ui\|api` | Download workflow JSON |
| `POST .../workflow/seed` | Copy `bundled` or `scene` template |
| `POST .../workflow/sync` | Store UI JSON, API JSON, and/or bindings |

## ComfyUI Cloud round trip

1. Create a scene, its scene version, and a shot version.
2. Add characters/locations/images/audio to the scene pool.
3. Open the shot version's **Workflow** page.
4. Click **Use bundled workflow** or **Use scene workflow**. The bundled
   sample is a two-subject Vidu workflow, so add exactly two characters to the
   scene pool first (or use a custom workflow for a different cast).
5. **Download UI workflow** and open <https://cloud.comfy.org>.
6. Drag the UI JSON onto the ComfyUI canvas and edit the graph.
7. In ComfyUI, save the UI workflow and export the API workflow.
8. Back in Skyfilm, drag both files into the matching JSON fields and click
   **Sync workflow**.
9. Click **Render** on the shot version.

If only the UI JSON is synced, `api_stale` is set and Render refuses to submit
until the API JSON is exported and synced. If a workflow uses a node ID that no
longer exists, the sync endpoint lists the broken slot instead of submitting a
bad graph.

### Scope

- Custom workflow execution is supported by `adapter_key = "comfyui"` (ComfyUI
  Cloud).
- `comfy_router` remains a fixed model API and ignores stored workflows.
- `mock` ignores stored workflows.
- Audio upload through ComfyUI Cloud is not yet verified; use image-only
  workflows until that adapter path is tested.
- Auto-conversion of UI JSON to API JSON is intentionally unsupported.
