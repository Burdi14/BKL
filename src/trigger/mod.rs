#![allow(dead_code, unused_variables)]

use kernel::prelude::*;

use crate::config::{TriggerKind, CONFIG};

pub mod icmp;

pub fn install() -> Result<()> {
    for t in CONFIG.triggers {
        match t {
            TriggerKind::Icmp => icmp::install()?,
        }
    }
    Ok(())
}

pub fn remove() {
    for t in CONFIG.triggers {
        match t {
            TriggerKind::Icmp => icmp::remove(),
        }
    }
}
