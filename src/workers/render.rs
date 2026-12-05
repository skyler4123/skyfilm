use loco_rs::prelude::*;
use serde::{Deserialize, Serialize};

pub struct RenderWorker {
    pub ctx: AppContext,
}

#[derive(Deserialize, Debug, Serialize)]
pub struct RenderWorkerArgs {
    pub shot_version_id: i64,
}

#[async_trait]
impl BackgroundWorker<RenderWorkerArgs> for RenderWorker {
    fn build(ctx: &AppContext) -> Self {
        Self { ctx: ctx.clone() }
    }

    async fn perform(&self, args: RenderWorkerArgs) -> Result<()> {
        crate::render::process(&self.ctx, args.shot_version_id).await
    }
}
