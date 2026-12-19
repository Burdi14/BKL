// SPDX-License-Identifier: GPL-2.0

#![allow(dead_code, unused_variables)]

use kernel::prelude::*;

pub mod fork;
pub mod getdents;

pub fn install() -> Result<()> {
    fork::install()?;
    if let Err(e) = getdents::install() {
        fork::remove();
        return Err(e);
    }
    Ok(())
}

pub fn remove() {
    getdents::remove();
    fork::remove();
}

fn parse_pid(bytes: &[u8]) -> Option<usize> {
    if bytes.is_empty() {
        return None;
    }
    let mut val: usize = 0;
    for &b in bytes {
        if !b.is_ascii_digit() {
            return None;
        }
        val = val.checked_mul(10)?.checked_add((b - b'0') as usize)?;
    }
    Some(val)
}
