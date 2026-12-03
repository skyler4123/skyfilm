use loco_rs::prelude::*;
use skyfilm::models::users::{self, RegisterParams};

use super::{fake_email, fake_name, Factory};

/// Build a persisted user through the normal registration path.
#[derive(Clone, Default)]
pub struct UserFactory {
    name: Option<String>,
    email: Option<String>,
    password: Option<String>,
}

impl UserFactory {
    #[must_use]
    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = Some(name.into());
        self
    }

    #[must_use]
    pub fn email(mut self, email: impl Into<String>) -> Self {
        self.email = Some(email.into());
        self
    }

    #[must_use]
    pub fn password(mut self, password: impl Into<String>) -> Self {
        self.password = Some(password.into());
        self
    }
}

#[async_trait::async_trait]
impl Factory for UserFactory {
    type Model = users::Model;

    async fn create(self, db: &DatabaseConnection) -> ModelResult<Self::Model> {
        users::Model::create_with_password(
            db,
            &RegisterParams {
                name: self.name.unwrap_or_else(fake_name),
                email: self.email.unwrap_or_else(fake_email),
                password: self.password.unwrap_or_else(|| "password123".to_string()),
            },
        )
        .await
    }
}

#[must_use]
pub fn user() -> UserFactory {
    UserFactory::default()
}
