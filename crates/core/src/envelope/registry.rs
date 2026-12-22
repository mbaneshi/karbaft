//! Receptors (what a type is) and channels (what a door allows), declared
//! at boot by the kernel or a module.

use super::types::{Direction, Sensitivity, Trust};
use serde_json::Value;
use std::collections::BTreeMap;

/// One envelope type. A type has one definition everywhere.
#[derive(Debug, Clone, Copy)]
pub struct Receptor {
    /// e.g. `message.text`.
    pub type_id: &'static str,
    pub version: u32,
    pub direction: Direction,
    pub max_inline_bytes: usize,
    pub default_trust: Trust,
    pub default_sensitivity: Sensitivity,
    /// 0: kept until deleted.
    pub retention_days: u32,
    /// The channels it may come through or leave by; empty: any.
    pub allowed_channels: &'static [&'static str],
    /// Refuses an inline payload that is not of this type.
    pub validate: fn(&Value) -> Result<(), String>,
}

impl Receptor {
    fn same_as(&self, o: &Receptor) -> bool {
        self.version == o.version
            && self.direction == o.direction
            && self.max_inline_bytes == o.max_inline_bytes
            && self.default_trust == o.default_trust
            && self.default_sensitivity == o.default_sensitivity
            && self.retention_days == o.retention_days
            && self.allowed_channels == o.allowed_channels
    }
}

/// One door.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Channel {
    pub id: &'static str,
    /// The most an envelope through this door is trusted.
    pub ceiling: Trust,
    /// What comes through it is at least this private.
    pub default_sensitivity: Sensitivity,
}

#[derive(Debug, Default)]
pub struct Registry {
    receptors: BTreeMap<&'static str, Receptor>,
    channels: BTreeMap<&'static str, Channel>,
}

impl Registry {
    /// Declaring a type twice with one definition is fine; with another it
    /// stops the boot.
    pub fn register_receptor(&mut self, r: Receptor) -> anyhow::Result<()> {
        match self.receptors.get(r.type_id) {
            Some(old) if !old.same_as(&r) => {
                anyhow::bail!("envelope type {} is declared twice, differently", r.type_id)
            }
            _ => self.receptors.insert(r.type_id, r),
        };
        Ok(())
    }

    pub fn register_channel(&mut self, c: Channel) -> anyhow::Result<()> {
        match self.channels.get(c.id) {
            Some(old) if *old != c => {
                anyhow::bail!("envelope channel {} is declared twice, differently", c.id)
            }
            _ => self.channels.insert(c.id, c),
        };
        Ok(())
    }

    /// No module declared a type or a channel: nothing can be admitted.
    pub fn is_empty(&self) -> bool {
        self.receptors.is_empty() && self.channels.is_empty()
    }

    pub fn receptor(&self, type_id: &str) -> Option<&Receptor> {
        self.receptors.get(type_id)
    }

    pub fn channel(&self, id: &str) -> Option<&Channel> {
        self.channels.get(id)
    }
}
