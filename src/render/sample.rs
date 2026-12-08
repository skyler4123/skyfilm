//! Bundled reference-to-video sample data.
//!
//! The Vidu Q2 workflow and its two reference images ship together so a fresh
//! local install has a complete sample. The original workflow runs on Comfy
//! Cloud when the account has a paid plan; the same images and prompt also feed
//! the credit-backed Comfy Router model.

/// One reference image and the `LoadImage` node it fills in the workflow.
pub struct SampleImage {
    pub node: &'static str,
    pub filename: &'static str,
    pub content_type: &'static str,
    pub bytes: &'static [u8],
}

/// The exported ComfyUI API-format workflow.
pub const VIDU_Q2_R2V_WORKFLOW_JSON: &str =
    include_str!("../../sample/comfyui/vidu_q2_r2v/workflow_api.json");
const SUBJECT_A: &[u8] =
    include_bytes!("../../sample/comfyui/vidu_q2_r2v/api_vidu_q2_r2v_red_haired_girl.jpg");
const SUBJECT_B: &[u8] = include_bytes!("../../sample/comfyui/vidu_q2_r2v/vintage_robot.jpg");

/// Reference images in `character1`, `character2` order.
pub const REFERENCE_IMAGES: &[SampleImage] = &[
    SampleImage {
        node: "40",
        filename: "api_vidu_q2_r2v_red_haired_girl.jpg",
        content_type: "image/jpeg",
        bytes: SUBJECT_A,
    },
    SampleImage {
        node: "42",
        filename: "vintage_robot.jpg",
        content_type: "image/jpeg",
        bytes: SUBJECT_B,
    },
];

/// Read the sample prompt embedded in the exported workflow.
#[must_use]
pub fn workflow_prompt() -> Option<String> {
    let workflow: serde_json::Value = serde_json::from_str(VIDU_Q2_R2V_WORKFLOW_JSON).ok()?;
    workflow
        .get("41")?
        .get("inputs")?
        .get("prompt")?
        .as_str()
        .map(str::to_string)
}

/// Rewrite the Vidu `@a`/`@b` subject markers for Wan's `character1`/
/// `character2` reference syntax.
#[must_use]
pub fn router_prompt() -> Option<String> {
    workflow_prompt().map(|prompt| {
        prompt
            .replace("@a(", "the woman from reference image 1 (")
            .replace("@b(", "the robot from reference image 2 (")
    })
}
