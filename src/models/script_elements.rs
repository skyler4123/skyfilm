use loco_rs::prelude::*;

pub use super::_entities::script_elements::{ActiveModel, Column, Entity, Model};

#[async_trait::async_trait]
impl ActiveModelBehavior for ActiveModel {
    async fn before_save<C>(self, _db: &C, insert: bool) -> std::result::Result<Self, DbErr>
    where
        C: ConnectionTrait,
    {
        let mut this = self;
        if insert {
            crate::models::assign_uid(&mut this.uid);
        } else if this.updated_at.is_unchanged() {
            this.updated_at = ActiveValue::Set(chrono::Utc::now().into());
        }
        Ok(this)
    }
}

impl Model {
    /// Find a script element by its public UID.
    ///
    /// # Errors
    /// Returns `ModelError::EntityNotFound` when no element has the UID.
    pub async fn find_by_uid(db: &DatabaseConnection, uid: Uuid) -> ModelResult<Self> {
        let model = Entity::find().filter(Column::Uid.eq(uid)).one(db).await?;
        model.ok_or(ModelError::EntityNotFound)
    }

    /// The project this element belongs to.
    ///
    /// # Errors
    /// Returns a database error when the query fails.
    pub async fn project(&self, db: &DatabaseConnection) -> ModelResult<super::projects::Model> {
        self.find_related(super::projects::Entity)
            .one(db)
            .await?
            .ok_or(ModelError::EntityNotFound)
    }

    /// The scene this element belongs to.
    ///
    /// # Errors
    /// Returns a database error when the query fails.
    pub async fn scene(&self, db: &DatabaseConnection) -> ModelResult<super::scenes::Model> {
        self.find_related(super::scenes::Entity)
            .one(db)
            .await?
            .ok_or(ModelError::EntityNotFound)
    }

    /// The asset cast as the character for this element, when present.
    ///
    /// # Errors
    /// Returns a database error when the query fails.
    pub async fn character_asset(
        &self,
        db: &DatabaseConnection,
    ) -> ModelResult<Option<super::assets::Model>> {
        Ok(self.find_related(super::assets::Entity).one(db).await?)
    }

    /// Shots that adapt this script element.
    ///
    /// # Errors
    /// Returns a database error when the query fails.
    pub async fn shots(&self, db: &DatabaseConnection) -> ModelResult<Vec<super::shots::Model>> {
        let rows = super::shots_script_elements_link::Entity::find()
            .filter(super::shots_script_elements_link::Column::ScriptElementId.eq(self.id))
            .order_by_asc(super::shots_script_elements_link::Column::Position)
            .find_with_related(super::shots::Entity)
            .all(db)
            .await?;
        Ok(rows
            .into_iter()
            .flat_map(|(_, shots)| shots)
            .collect::<Vec<_>>())
    }
}

impl ActiveModel {}

impl Entity {}
