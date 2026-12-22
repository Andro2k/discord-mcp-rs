use reqwest::Method;
use serde_json::{Map, Value, json};

use crate::domain::Change;

/// Traduce un cambio del dominio a método, ruta y cuerpo de la API.
pub fn to_request(change: &Change, guild: &str) -> (Method, String, Value) {
    match change {
        Change::CreateChannel {
            name,
            kind,
            parent_id,
        } => (
            Method::POST,
            format!("/guilds/{guild}/channels"),
            body([
                ("name", json!(name)),
                ("type", json!(kind.code())),
                ("parent_id", json!(parent_id)),
            ]),
        ),
        Change::UpdateChannel {
            channel_id,
            name,
            parent_id,
            position,
        } => (
            Method::PATCH,
            format!("/channels/{channel_id}"),
            body([
                ("name", json!(name)),
                ("parent_id", json!(parent_id)),
                ("position", json!(position)),
            ]),
        ),
        Change::CreateRole {
            name,
            permissions,
            color,
        } => (
            Method::POST,
            format!("/guilds/{guild}/roles"),
            body([
                ("name", json!(name)),
                // Sin este valor Discord copia los permisos de @everyone.
                ("permissions", json!(permissions.as_deref().unwrap_or("0"))),
                ("color", json!(color)),
            ]),
        ),
        Change::UpdateRole {
            role_id,
            name,
            permissions,
            color,
        } => (
            Method::PATCH,
            format!("/guilds/{guild}/roles/{role_id}"),
            body([
                ("name", json!(name)),
                ("permissions", json!(permissions)),
                ("color", json!(color)),
            ]),
        ),
        Change::SetPermission {
            channel_id,
            role_id,
            allow,
            deny,
        } => (
            Method::PUT,
            format!("/channels/{channel_id}/permissions/{role_id}"),
            body([
                ("type", json!(0)),
                ("allow", json!(allow)),
                ("deny", json!(deny)),
            ]),
        ),
    }
}

/// Omite los campos vacíos para no sobrescribir valores existentes.
fn body<const N: usize>(fields: [(&str, Value); N]) -> Value {
    let map: Map<String, Value> = fields
        .into_iter()
        .filter(|(_, value)| !value.is_null())
        .map(|(key, value)| (key.to_owned(), value))
        .collect();
    Value::Object(map)
}
