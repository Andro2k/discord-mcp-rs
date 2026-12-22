use rmcp::{handler::server::wrapper::Parameters, tool, tool_router};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::{application::GuildService, domain::Change};

#[derive(Deserialize, JsonSchema)]
pub struct PreviewRequest {
    change: Change,
}

#[derive(Deserialize, JsonSchema)]
pub struct ApplyRequest {
    plan_id: u64,
}

pub struct DiscordServer {
    service: GuildService,
}

impl DiscordServer {
    pub fn new(service: GuildService) -> Self {
        Self { service }
    }
}

fn present<T: Serialize>(result: anyhow::Result<T>) -> Result<String, String> {
    let value = result.map_err(|e| format!("{e:#}"))?;
    serde_json::to_string_pretty(&value).map_err(|e| e.to_string())
}

#[tool_router(server_handler)]
impl DiscordServer {
    #[tool(description = "Lista canales, categorías, roles y permisos")]
    async fn get_structure(&self) -> Result<String, String> {
        present(self.service.structure().await)
    }

    #[tool(
        description = "Prepara un cambio sin aplicarlo. Muestra el plan al usuario y espera su confirmación"
    )]
    async fn preview_change(
        &self,
        Parameters(request): Parameters<PreviewRequest>,
    ) -> Result<String, String> {
        present(self.service.preview(request.change).await)
    }

    #[tool(description = "Aplica un plan SOLO después de que el usuario lo confirme")]
    async fn apply_change(
        &self,
        Parameters(request): Parameters<ApplyRequest>,
    ) -> Result<String, String> {
        present(
            self.service
                .apply(request.plan_id)
                .await
                .map(|_| "Cambio aplicado"),
        )
    }
}
