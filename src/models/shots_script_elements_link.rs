use loco_rs::prelude::*;

pub use super::_entities::shots_script_elements_link::{ActiveModel, Column, Entity, Model};

#[async_trait::async_trait]
impl ActiveModelBehavior for ActiveModel {
    async fn before_save<C>(self, _db: &C, insert: bool) -> std::result::Result<Self, DbErr>
    where
        C: ConnectionTrait,
    {
        let mut this = self;
        if !insert && this.updated_at.is_unchanged() {
            this.updated_at = ActiveValue::Set(chrono::Utc::now().into());
        }
        Ok(this)
    }
}

impl Model {
    /// Link a shot to a script element.
    ///
    /// # Errors
    /// Returns a database error when the pair already exists or a foreign key
    /// is invalid.
    pub async fn link(
        db: &DatabaseConnection,
        shot_id: i64,
        script_element_id: i64,
        link_role: Option<String>,
        position: i64,
    ) -> ModelResult<Self> {
        ActiveModel {
            shot_id: ActiveValue::Set(shot_id),
            script_element_id: ActiveValue::Set(script_element_id),
            link_role: ActiveValue::Set(link_role),
            position: ActiveValue::Set(position),
            ..Default::default()
        }
        .insert(db)
        .await
        .map_err(ModelError::from)
    }

    /// The shot side of this link.
    ///
    /// # Errors
    /// Returns a database error when the query fails.
    pub async fn shot(&self, db: &DatabaseConnection) -> ModelResult<super::shots::Model> {
        self.find_related(super::shots::Entity)
            .one(db)
            .await?
            .ok_or(ModelError::EntityNotFound)
    }

    /// The script element side of this link.
    ///
    /// # Errors
    /// Returns a database error when the query fails.
    pub async fn script_element(
        &self,
        db: &DatabaseConnection,
    ) -> ModelResult<super::script_elements::Model> {
        self.find_related(super::script_elements::Entity)
            .one(db)
            .await?
            .ok_or(ModelError::EntityNotFound)
    }
}

impl ActiveModel {}

impl Entity {}
