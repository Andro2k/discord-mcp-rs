mod application;
mod domain;
mod infrastructure;
mod server;

use std::{env, sync::Arc};

use anyhow::{Context, Result};
use rmcp::{ServiceExt, transport::stdio};

#[tokio::main]
async fn main() -> Result<()> {
    let token = env::var("DISCORD_TOKEN").context("Falta DISCORD_TOKEN")?;
    let guild = env::var("DISCORD_GUILD_ID").context("Falta DISCORD_GUILD_ID")?;

    let gateway = Arc::new(infrastructure::DiscordHttp::new(token, guild)?);
    let service = application::GuildService::new(gateway);

    server::DiscordServer::new(service)
        .serve(stdio())
        .await?
        .waiting()
        .await?;
    Ok(())
}
