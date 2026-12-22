use anyhow::{Result, bail};
use async_trait::async_trait;
use reqwest::{Client, Method, Response, header};

use super::requests::to_request;
use crate::domain::{Change, DiscordGateway, Structure};

const API: &str = "https://discord.com/api/v10";

pub struct DiscordHttp {
    client: Client,
    guild: String,
}

impl DiscordHttp {
    pub fn new(token: String, guild: String) -> Result<Self> {
        let mut auth = header::HeaderValue::from_str(&format!("Bot {token}"))?;
        auth.set_sensitive(true);
        let headers = header::HeaderMap::from_iter([(header::AUTHORIZATION, auth)]);
        let client = Client::builder()
            .default_headers(headers)
            .user_agent("DiscordBot (https://localhost, 0.1.0)")
            .build()?;
        Ok(Self { client, guild })
    }

    async fn send(
        &self,
        method: Method,
        path: &str,
        body: Option<serde_json::Value>,
    ) -> Result<Response> {
        let mut request = self.client.request(method, format!("{API}{path}"));
        if let Some(body) = body {
            request = request.json(&body);
        }
        let response = request.send().await?;
        let status = response.status();
        if !status.is_success() {
            bail!("Discord respondió {status}: {}", response.text().await?);
        }
        Ok(response)
    }
}

#[async_trait]
impl DiscordGateway for DiscordHttp {
    async fn structure(&self) -> Result<Structure> {
        let guild = &self.guild;
        let channels = self
            .send(Method::GET, &format!("/guilds/{guild}/channels"), None)
            .await?;
        let roles = self
            .send(Method::GET, &format!("/guilds/{guild}/roles"), None)
            .await?;
        Ok(Structure {
            channels: channels.json().await?,
            roles: roles.json().await?,
        })
    }

    async fn apply(&self, change: &Change) -> Result<()> {
        let (method, path, body) = to_request(change, &self.guild);
        self.send(method, &path, Some(body)).await?;
        Ok(())
    }
}
