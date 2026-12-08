//! Prompt resolution and workflow JSON validation.
//!
//! The compiler is deliberately split from the ComfyUI transport: it turns
//! relational library records into a prompt and validates the node/input paths
//! that the transport will patch. It never calls a provider and never writes
//! files.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::models::shot_versions::{ShotCharacterBinding, ShotLocationBinding};

/// A versioned map of workflow slot names to node/input paths.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct WorkflowBindings {
    #[serde(default = "default_version")]
    pub version: u32,
    #[serde(default)]
    pub slots: BTreeMap<String, SlotBinding>,
}

impl Default for WorkflowBindings {
    fn default() -> Self {
        Self {
            version: default_version(),
            slots: BTreeMap::new(),
        }
    }
}

/// One node input the compiler or adapter may patch.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SlotBinding {
    pub node: String,
    #[serde(default)]
    pub class_type: Option<String>,
    pub input: String,
    /// `prompt`, `negative_prompt`, `seed`, `image`, `audio`, or `text`.
    pub kind: String,
    /// When false, user edits in ComfyUI are preserved.
    #[serde(default = "default_true")]
    pub managed: bool,
}

impl WorkflowBindings {
    /// Parse and validate the JSON stored in `bindings_json`.
    ///
    /// # Errors
    /// Returns a human-readable message when the JSON does not match the
    /// versioned binding schema.
    pub fn parse(value: &Value) -> Result<Self, String> {
        let bindings: Self =
            serde_json::from_value(value.clone()).map_err(|error| error.to_string())?;
        if bindings.version != 1 {
            return Err(format!(
                "unsupported binding schema version {}",
                bindings.version
            ));
        }
        Ok(bindings)
    }

    /// Return the managed slot of a kind, if one is declared.
    #[must_use]
    pub fn managed_slot(&self, kind: &str) -> Option<(&str, &SlotBinding)> {
        self.slots
            .iter()
            .find(|(_, slot)| slot.managed && slot.kind == kind)
            .map(|(name, slot)| (name.as_str(), slot))
    }
}

/// Validate that every declared slot points at an existing node and input.
///
/// # Errors
/// Returns one message per broken slot. An empty vector means the workflow is
/// structurally compatible with the bindings.
#[must_use]
pub fn validate_bindings(api: &Value, bindings: &WorkflowBindings) -> Vec<String> {
    let Some(root) = api.as_object() else {
        return vec!["API workflow root must be an object".to_string()];
    };
    let mut errors = Vec::new();
    if root.is_empty() {
        errors.push("API workflow must contain at least one node".to_string());
        return errors;
    }
    for (slot_name, slot) in &bindings.slots {
        let Some(node) = root.get(&slot.node) else {
            errors.push(format!(
                "slot '{slot_name}' targets node '{}', which is not in the API workflow",
                slot.node
            ));
            continue;
        };
        if let Some(class_type) = &slot.class_type {
            let actual = node.get("class_type").and_then(Value::as_str);
            if actual != Some(class_type.as_str()) {
                errors.push(format!(
                    "slot '{slot_name}' expects node '{}' to be '{class_type}', found {}",
                    slot.node,
                    actual.unwrap_or("<missing>")
                ));
            }
        }
        match node.get("inputs").and_then(Value::as_object) {
            Some(inputs) if inputs.contains_key(&slot.input) => {}
            Some(_) => errors.push(format!(
                "slot '{slot_name}' targets input '{}' on node '{}', which does not exist",
                slot.input, slot.node
            )),
            None => errors.push(format!(
                "slot '{slot_name}' targets node '{}', which has no inputs object",
                slot.node
            )),
        }
    }
    errors
}

/// Return true when the JSON is a ComfyUI UI/Save document.
#[must_use]
pub fn is_ui_workflow(value: &Value) -> bool {
    value.get("nodes").is_some_and(Value::is_array)
        && value.get("links").is_some_and(Value::is_array)
}

/// Return true when the JSON is a ComfyUI API-format prompt document.
#[must_use]
pub fn is_api_workflow(value: &Value) -> bool {
    value.as_object().is_some_and(|root| {
        !root.is_empty()
            && root.values().all(|node| {
                node.get("class_type").is_some_and(Value::is_string)
                    && node.get("inputs").is_some_and(Value::is_object)
            })
    })
}

/// Patch managed prompt and seed inputs in an API workflow.
///
/// # Errors
/// Returns an error when a managed slot is missing from the workflow. Asset
/// inputs are patched by the render adapter after upload, not here.
pub fn patch_workflow(
    api: &mut Value,
    bindings: &WorkflowBindings,
    prompt: Option<&str>,
    seed: Option<u64>,
) -> Result<(), String> {
    if let (Some(prompt), Some((_, slot))) = (prompt, bindings.managed_slot("prompt")) {
        set_input(api, slot, Value::String(prompt.to_string()))?;
    }
    if let (Some(seed), Some((_, slot))) = (seed, bindings.managed_slot("seed")) {
        set_input(api, slot, Value::from(seed))?;
    }
    Ok(())
}

/// Set one managed input on a workflow node.
///
/// # Errors
/// Returns an error when the node or input is absent.
pub fn set_input(api: &mut Value, slot: &SlotBinding, value: Value) -> Result<(), String> {
    api.get_mut(&slot.node)
        .and_then(|node| node.get_mut("inputs"))
        .and_then(|inputs| inputs.get_mut(&slot.input))
        .map(|target| *target = value)
        .ok_or_else(|| {
            format!(
                "workflow node '{}' is missing input '{}'",
                slot.node, slot.input
            )
        })
}

/// Resolve the prompt for one shot version from its scene pool and bindings.
///
/// The template is deterministic:
/// `shared → @char(...) → Setting: location. Lighting: notes. → action`.
/// Empty overrides mean "inherit". Character fragments keep their `@alias(...)`
/// markers because adapters may translate them to provider-specific reference
/// syntax.
#[must_use]
pub fn compile_prompt(
    scene_shared_prompt: &str,
    characters: &[ShotCharacterBinding],
    locations: &[ShotLocationBinding],
    action_prompt: Option<&str>,
) -> String {
    let mut parts = Vec::new();
    let shared = scene_shared_prompt.trim();
    if !shared.is_empty() {
        parts.push(shared.to_string());
    }

    for binding in characters {
        let fragment = binding
            .binding
            .prompt_override
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .or_else(|| {
                binding
                    .pool
                    .prompt_override
                    .as_deref()
                    .map(str::trim)
                    .filter(|value| !value.is_empty())
            })
            .unwrap_or_else(|| binding.character.prompt.trim());
        if fragment.is_empty() {
            continue;
        }
        parts.push(format!(
            "@{}({})",
            binding.pool.alias,
            sanitize_fragment(fragment)
        ));
    }

    let mut primary_setting = None;
    let mut other_settings = Vec::new();
    for binding in locations {
        let fragment = binding
            .binding
            .prompt_override
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .or_else(|| {
                binding
                    .pool
                    .prompt_override
                    .as_deref()
                    .map(str::trim)
                    .filter(|value| !value.is_empty())
            })
            .unwrap_or_else(|| binding.location.prompt.trim());
        if fragment.is_empty() {
            continue;
        }
        let mut setting = format!("Setting: {fragment}.");
        let lighting = binding.location.lighting_notes.trim();
        if !lighting.is_empty() {
            setting.push_str(&format!(" Lighting: {lighting}."));
        }
        if binding.pool.is_primary {
            primary_setting = Some(setting);
        } else {
            other_settings.push(setting);
        }
    }
    if let Some(setting) = primary_setting {
        parts.push(setting);
    }
    parts.extend(other_settings);

    if let Some(action) = action_prompt
        .map(str::trim)
        .filter(|value| !value.is_empty())
    {
        parts.push(action.to_string());
    }

    normalize_whitespace(&parts.join(" "))
}

/// Replace parentheses that would break the `@alias(fragment)` syntax.
#[must_use]
pub fn sanitize_fragment(fragment: &str) -> String {
    fragment
        .replace(['(', ')'], ",")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .trim_matches(|character: char| character == ',' || character.is_whitespace())
        .to_string()
}

fn normalize_whitespace(value: &str) -> String {
    value.split_whitespace().collect::<Vec<_>>().join(" ")
}

const fn default_version() -> u32 {
    1
}

const fn default_true() -> bool {
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::shot_versions::{ShotCharacterBinding, ShotLocationBinding};
    use crate::models::{characters, locations, scene_version_characters, scene_version_locations};
    use crate::models::{shot_version_characters, shot_version_locations};

    fn character_binding(
        alias: &str,
        prompt: &str,
        shot_override: Option<&str>,
    ) -> ShotCharacterBinding {
        ShotCharacterBinding {
            binding: shot_version_characters::Model {
                created_at: chrono::Utc::now().into(),
                updated_at: chrono::Utc::now().into(),
                id: 1,
                shot_version_id: 1,
                scene_version_character_id: 1,
                slot_key: format!("char.{alias}"),
                prompt_override: shot_override.map(str::to_string),
                sort_order: 0,
            },
            pool: scene_version_characters::Model {
                created_at: chrono::Utc::now().into(),
                updated_at: chrono::Utc::now().into(),
                id: 1,
                scene_version_id: 1,
                character_id: 1,
                alias: alias.to_string(),
                prompt_override: None,
                sort_order: 0,
            },
            character: characters::Model {
                created_at: chrono::Utc::now().into(),
                updated_at: chrono::Utc::now().into(),
                id: 1,
                uid: uuid::Uuid::new_v4(),
                project_id: 1,
                name: "Character".to_string(),
                slug: "character".to_string(),
                prompt: prompt.to_string(),
                voice_notes: String::new(),
                ref_file_id: None,
                metadata_json: None,
            },
        }
    }

    fn location_binding(prompt: &str, primary: bool) -> ShotLocationBinding {
        ShotLocationBinding {
            binding: shot_version_locations::Model {
                created_at: chrono::Utc::now().into(),
                updated_at: chrono::Utc::now().into(),
                id: 1,
                shot_version_id: 1,
                scene_version_location_id: 1,
                slot_key: Some("location".to_string()),
                prompt_override: None,
                sort_order: 0,
            },
            pool: scene_version_locations::Model {
                created_at: chrono::Utc::now().into(),
                updated_at: chrono::Utc::now().into(),
                id: 1,
                scene_version_id: 1,
                location_id: 1,
                prompt_override: None,
                is_primary: primary,
                sort_order: 0,
            },
            location: locations::Model {
                created_at: chrono::Utc::now().into(),
                updated_at: chrono::Utc::now().into(),
                id: 1,
                uid: uuid::Uuid::new_v4(),
                project_id: 1,
                name: "Forest".to_string(),
                slug: "forest".to_string(),
                prompt: prompt.to_string(),
                lighting_notes: "low key".to_string(),
                ref_file_id: None,
                ambience_file_id: None,
                metadata_json: None,
            },
        }
    }

    #[test]
    fn compiles_shared_characters_location_and_action() {
        let prompt = compile_prompt(
            "cinematic lighting",
            &[character_binding("a", "red-haired woman", None)],
            &[location_binding("muted green forest", true)],
            Some("she walks forward"),
        );
        assert_eq!(
            prompt,
            "cinematic lighting @a(red-haired woman) Setting: muted green forest. Lighting: low key. she walks forward"
        );
    }

    #[test]
    fn shot_override_wins_over_character_prompt() {
        let prompt = compile_prompt(
            "",
            &[character_binding(
                "a",
                "red-haired woman",
                Some("woman in armor"),
            )],
            &[],
            None,
        );
        assert_eq!(prompt, "@a(woman in armor)");
    }

    #[test]
    fn fragments_cannot_break_alias_syntax() {
        assert_eq!(sanitize_fragment("woman (angry)"), "woman ,angry");
        let prompt = compile_prompt(
            "",
            &[character_binding("a", "woman (angry)", None)],
            &[],
            None,
        );
        assert_eq!(prompt, "@a(woman ,angry)");
    }

    #[test]
    fn validates_node_paths() {
        let api = serde_json::json!({
            "41": { "class_type": "CLIPTextEncode", "inputs": { "text": "hello" } }
        });
        let bindings = WorkflowBindings {
            version: 1,
            slots: BTreeMap::from([(
                "prompt".to_string(),
                SlotBinding {
                    node: "41".to_string(),
                    class_type: Some("CLIPTextEncode".to_string()),
                    input: "text".to_string(),
                    kind: "prompt".to_string(),
                    managed: true,
                },
            )]),
        };
        assert!(validate_bindings(&api, &bindings).is_empty());
        assert!(validate_bindings(&serde_json::json!({}), &bindings).len() == 1);
    }
}
