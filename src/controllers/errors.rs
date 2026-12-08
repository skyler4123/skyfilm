use loco_rs::prelude::*;

use crate::dtos::common::{FieldError, ValidationErrors};

/// Render a model error as the stable JSON error envelope.
///
/// Validation errors become 422 field errors and `EntityNotFound` becomes a
/// 404. Every other model error keeps Loco's normal error mapping.
///
/// # Errors
/// Returns the original error for anything that is not a validation or
/// not-found error.
pub fn model_error_response(error: ModelError) -> Result<Response> {
    match error {
        ModelError::Validation(errors) => {
            let mut fields = Vec::new();
            for (field, list) in errors.errors {
                for error in list {
                    fields.push(FieldError {
                        field: field.clone(),
                        code: error.code,
                        message: error.message,
                    });
                }
            }
            format::render()
                .status(422)
                .json(ValidationErrors { errors: fields })
        }
        ModelError::EntityNotFound => format::render().status(404).json(ValidationErrors {
            errors: vec![FieldError {
                field: "base".to_string(),
                code: "not_found".to_string(),
                message: None,
            }],
        }),
        error => Err(error.into()),
    }
}
