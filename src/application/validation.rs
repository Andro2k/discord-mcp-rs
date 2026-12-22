use anyhow::{Context, Result, bail};
use serde_json::{Value, json};

use crate::domain::{Change, Channel, ChannelKind, Role, Structure};

const ADMINISTRATOR: u64 = 1 << 3;

/// Valida un cambio y devuelve el estado actual de lo que se va a tocar.
pub fn inspect(change: &Change, current: &Structure) -> Result<Value> {
    Ok(match change {
        Change::CreateChannel { parent_id, .. } => {
            check_parent(current, parent_id.as_deref())?;
            Value::Null
        }
        Change::UpdateChannel {
            channel_id,
            parent_id,
            ..
        } => {
            check_parent(current, parent_id.as_deref())?;
            json!(channel(current, channel_id)?)
        }
        Change::CreateRole { permissions, .. } => {
            check_permissions(permissions.as_deref())?;
            Value::Null
        }
        Change::UpdateRole {
            role_id,
            permissions,
            ..
        } => {
            check_permissions(permissions.as_deref())?;
            json!(role(current, role_id)?)
        }
        Change::SetPermission {
            channel_id,
            role_id,
            allow,
            deny,
        } => {
            check_permissions(Some(allow))?;
            check_permissions(Some(deny))?;
            role(current, role_id)?;
            let target = channel(current, channel_id)?;
            let previous = target
                .permission_overwrites
                .iter()
                .find(|o| &o.id == role_id);
            json!({ "channel": target.name, "overwrite": previous })
        }
    })
}

fn channel<'a>(current: &'a Structure, id: &str) -> Result<&'a Channel> {
    current
        .channels
        .iter()
        .find(|c| c.id == id)
        .context("El canal no existe en este servidor")
}

fn role<'a>(current: &'a Structure, id: &str) -> Result<&'a Role> {
    current
        .roles
        .iter()
        .find(|r| r.id == id)
        .context("El rol no existe en este servidor")
}

fn check_parent(current: &Structure, parent: Option<&str>) -> Result<()> {
    let Some(id) = parent else { return Ok(()) };
    if channel(current, id)?.kind != ChannelKind::Category.code() {
        bail!("parent_id debe ser una categoría");
    }
    Ok(())
}

fn check_permissions(bits: Option<&str>) -> Result<()> {
    if let Some(text) = bits {
        let value: u64 = text.parse().context("Permisos inválidos")?;
        if value & ADMINISTRATOR != 0 {
            bail!("No se permite otorgar Administrador");
        }
    }
    Ok(())
}
