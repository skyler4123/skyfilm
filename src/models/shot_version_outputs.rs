use loco_rs::prelude::*;

pub use super::_entities::shot_version_outputs::{ActiveModel, Column, Entity, Model};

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
    /// Find an output by its public UID.
    ///
    /// # Errors
    /// Returns `ModelError::EntityNotFound` when no output has the UID.
    pub async fn find_by_uid(db: &DatabaseConnection, uid: Uuid) -> ModelResult<Self> {
        let model = Entity::find().filter(Column::Uid.eq(uid)).one(db).await?;
        model.ok_or(ModelError::EntityNotFound)
    }

    /// The stored file that contains this output's bytes, when linked.
    ///
    /// # Errors
    /// Returns a database error when the query fails.
    pub async fn file(&self, db: &DatabaseConnection) -> ModelResult<Option<super::files::Model>> {
        let Some(file_id) = self.file_id else {
            return Ok(None);
        };
        Ok(super::files::Entity::find_by_id(file_id).one(db).await?)
    }

    /// The shot version that produced this output.
    ///
    /// # Errors
    /// Returns a database error when the query fails.
    pub async fn shot_version(
        &self,
        db: &DatabaseConnection,
    ) -> ModelResult<super::shot_versions::Model> {
        self.find_related(super::shot_versions::Entity)
            .one(db)
            .await?
            .ok_or(ModelError::EntityNotFound)
    }

    /// Downstream shot versions that reference this output.
    ///
    /// # Errors
    /// Returns a database error when the query fails.
    pub async fn linked_shot_versions(
        &self,
        db: &DatabaseConnection,
    ) -> ModelResult<Vec<super::shot_versions::Model>> {
        let rows = super::shot_version_outputs_shot_versions_link::Entity::find()
            .filter(
                super::shot_version_outputs_shot_versions_link::Column::ShotVersionOutputId
                    .eq(self.id),
            )
            .order_by_asc(super::shot_version_outputs_shot_versions_link::Column::ShotVersionId)
            .find_with_related(super::shot_versions::Entity)
            .all(db)
            .await?;
        Ok(rows
            .into_iter()
            .flat_map(|(_, versions)| versions)
            .collect::<Vec<_>>())
    }
}

impl ActiveModel {}

impl Entity {}
