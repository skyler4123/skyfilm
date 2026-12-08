use loco_rs::prelude::*;

/// Normalize a human name into a project-local slug.
///
/// Slugs are used in prompt aliases and folder names, so they are limited to
/// lowercase ASCII letters, digits, and underscores.
#[must_use]
pub fn slugify(name: &str) -> String {
    let mut slug = String::with_capacity(name.len());
    let mut last_was_separator = false;
    for character in name.chars().flat_map(char::to_lowercase) {
        if character.is_ascii_alphanumeric() {
            slug.push(character);
            last_was_separator = false;
        } else if !last_was_separator && !slug.is_empty() {
            slug.push('_');
            last_was_separator = true;
        }
        if slug.len() >= 64 {
            break;
        }
    }
    while slug.ends_with('_') {
        slug.pop();
    }
    if slug.is_empty() {
        "untitled".to_string()
    } else {
        slug
    }
}

/// Validate and trim a library record name.
///
/// # Errors
/// Returns a field error when the name is empty or longer than 120 characters.
pub fn validate_name(name: &str) -> ModelResult<String> {
    let name = name.trim();
    if name.is_empty() {
        return Err(crate::models::field_error("name", "required"));
    }
    if name.chars().count() > 120 {
        return Err(crate::models::field_error("name", "too_long"));
    }
    Ok(name.to_string())
}

/// Validate an explicit slug, or derive one from the name.
///
/// # Errors
/// Returns a field error when the slug is empty, too long, or contains
/// characters outside `[a-z0-9_]`.
pub fn resolve_slug(name: &str, slug: Option<&str>) -> ModelResult<String> {
    let slug = match slug.map(str::trim).filter(|value| !value.is_empty()) {
        Some(slug) => slug.to_ascii_lowercase(),
        None => slugify(name),
    };
    if slug.is_empty() {
        return Err(crate::models::field_error("slug", "required"));
    }
    if slug.chars().count() > 64 {
        return Err(crate::models::field_error("slug", "too_long"));
    }
    if !slug.chars().all(|character| {
        character.is_ascii_lowercase() || character.is_ascii_digit() || character == '_'
    }) {
        return Err(crate::models::field_error("slug", "invalid"));
    }
    Ok(slug)
}

/// Validate an optional file reference and its media kind.
///
/// A library record may exist before its media is uploaded, so `None` is
/// valid. When a file is provided it must belong to the same project and have
/// the expected `files.kind`.
///
/// # Errors
/// Returns `EntityNotFound` when the file is missing or belongs to another
/// project, or a field error when its media kind is wrong.
pub async fn validate_file(
    db: &DatabaseConnection,
    project_id: i64,
    file_id: Option<i64>,
    expected_kind: &str,
    field: &str,
) -> ModelResult<Option<i64>> {
    let Some(file_id) = file_id else {
        return Ok(None);
    };
    let file = super::files::Entity::find_by_id(file_id)
        .one(db)
        .await?
        .ok_or(ModelError::EntityNotFound)?;
    let folder = super::folders::Entity::find_by_id(file.folder_id)
        .one(db)
        .await?
        .ok_or(ModelError::EntityNotFound)?;
    if folder.project_id != project_id {
        return Err(ModelError::EntityNotFound);
    }
    if file.kind != expected_kind {
        return Err(crate::models::field_error(field, "wrong_media_kind"));
    }
    Ok(Some(file_id))
}

/// Resolve a public file UID to a project-scoped file id and validate its
/// media kind.
///
/// # Errors
/// Returns `EntityNotFound` when the file is missing or in another project,
/// or a field error when the media kind is wrong.
pub async fn resolve_file_uid(
    db: &DatabaseConnection,
    project_id: i64,
    uid: Option<Uuid>,
    expected_kind: &str,
    field: &str,
) -> ModelResult<Option<i64>> {
    let Some(uid) = uid else {
        return Ok(None);
    };
    let file = super::files::Entity::find()
        .filter(super::files::Column::Uid.eq(uid))
        .one(db)
        .await?
        .ok_or(ModelError::EntityNotFound)?;
    validate_file(db, project_id, Some(file.id), expected_kind, field).await
}

/// Validate an alias token such as `a` or `subject1`.
///
/// The `@` sigil is added by the prompt compiler, not stored in the database.
///
/// # Errors
/// Returns a field error when the alias is empty, too long, or malformed.
pub fn validate_alias(alias: &str) -> ModelResult<String> {
    let alias = alias.trim().trim_start_matches('@').to_ascii_lowercase();
    if alias.is_empty() {
        return Err(crate::models::field_error("alias", "required"));
    }
    if alias.chars().count() > 16 {
        return Err(crate::models::field_error("alias", "too_long"));
    }
    if !alias.chars().all(|character| {
        character.is_ascii_lowercase() || character.is_ascii_digit() || character == '_'
    }) {
        return Err(crate::models::field_error("alias", "invalid"));
    }
    Ok(alias)
}

/// A stable default alias for a zero-based pool position: `a`, `b`, …, `z`,
/// then `a2`, `b2`, …
#[must_use]
pub fn default_alias(index: usize) -> String {
    let letter = char::from(b'a' + u8::try_from(index % 26).unwrap_or(0));
    if index < 26 {
        letter.to_string()
    } else {
        format!("{letter}{}", index / 26 + 1)
    }
}
