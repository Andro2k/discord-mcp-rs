use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ChannelKind {
    Category,
    Text,
    Voice,
    Announcement,
    Forum,
}

impl ChannelKind {
    pub fn code(self) -> u8 {
        match self {
            Self::Text => 0,
            Self::Voice => 2,
            Self::Category => 4,
            Self::Announcement => 5,
            Self::Forum => 15,
        }
    }
}

/// Cambios permitidos. No existe ninguno que borre, expulse o banee.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "action", rename_all = "snake_case")]
pub enum Change {
    CreateChannel {
        name: String,
        kind: ChannelKind,
        parent_id: Option<String>,
    },
    UpdateChannel {
        channel_id: String,
        name: Option<String>,
        parent_id: Option<String>,
        position: Option<u32>,
    },
    CreateRole {
        name: String,
        permissions: Option<String>,
        color: Option<u32>,
    },
    UpdateRole {
        role_id: String,
        name: Option<String>,
        permissions: Option<String>,
        color: Option<u32>,
    },
    /// Reemplaza el permiso de un rol en un canal (bits en decimal).
    SetPermission {
        channel_id: String,
        role_id: String,
        allow: String,
        deny: String,
    },
}
