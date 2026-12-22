use std::{collections::HashMap, sync::Arc};

use anyhow::{Context, Result, bail};
use serde::Serialize;
use serde_json::Value;
use tokio::sync::Mutex;

use super::validation::inspect;
use crate::domain::{Change, DiscordGateway, Structure};

#[derive(Debug, Clone, Serialize)]
pub struct Plan {
    pub id: u64,
    pub before: Value,
    pub change: Change,
}

#[derive(Default)]
struct Pending {
    last_id: u64,
    plans: HashMap<u64, Plan>,
}

pub struct GuildService {
    gateway: Arc<dyn DiscordGateway>,
    pending: Mutex<Pending>,
}

impl GuildService {
    pub fn new(gateway: Arc<dyn DiscordGateway>) -> Self {
        Self {
            gateway,
            pending: Mutex::default(),
        }
    }

    pub async fn structure(&self) -> Result<Structure> {
        self.gateway.structure().await
    }

    pub async fn preview(&self, change: Change) -> Result<Plan> {
        let before = inspect(&change, &self.gateway.structure().await?)?;
        let mut pending = self.pending.lock().await;
        pending.last_id += 1;
        let plan = Plan {
            id: pending.last_id,
            before,
            change,
        };
        pending.plans.insert(plan.id, plan.clone());
        Ok(plan)
    }

    pub async fn apply(&self, plan_id: u64) -> Result<()> {
        let plan = self.pending.lock().await.plans.remove(&plan_id);
        let plan = plan.context("Plan inexistente o ya usado")?;
        if inspect(&plan.change, &self.gateway.structure().await?)? != plan.before {
            bail!("El servidor cambió; genera otra vista previa");
        }
        self.gateway.apply(&plan.change).await
    }
}
