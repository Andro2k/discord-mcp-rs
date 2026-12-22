use anyhow::Result;
use async_trait::async_trait;

use super::{Change, Structure};

#[async_trait]
pub trait DiscordGateway: Send + Sync {
    async fn structure(&self) -> Result<Structure>;
    async fn apply(&self, change: &Change) -> Result<()>;
}
