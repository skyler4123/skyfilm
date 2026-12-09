# Vidu Q2 reference-to-video sample

This bundle is the built-in reference-to-video sample. The original exported
workflow runs on Comfy Cloud when the account has a paid plan. The same two
reference images and prompt also drive the credit-backed Comfy Router profile
`wan2_7_r2v`, which is the development default.

| File | Purpose |
|---|---|
| `workflow_api.json` | ComfyUI API-format workflow exported from `comfy.org` |
| `api_vidu_q2_r2v_red_haired_girl.jpg` | Reference subject A (`LoadImage` node `40`) |
| `vintage_robot.jpg` | Reference subject B (`LoadImage` node `42`) |

The Comfy Cloud adapter uploads both images, patches the `LoadImage` filenames,
optionally replaces the Vidu prompt from the shot version's director prompt, and
submits the workflow. The rendered video is stored in the shot version's folder.

The Comfy Router adapter reads the same prompt from node `41`, rewrites the Vidu
`@a`/`@b` markers to Wan's `character1`/`character2` syntax, sends both images as
reference images to `wan/wan2.7-r2v`, and stores the resulting video. It uses
the `comfyui` integration API key and the workspace's prepaid credits.

The sample prompt is read from `workflow_api.json` node `41` when a new shot
version is created. Edit the prompt on the shot version to change the render.
