#![allow(dead_code, unused_variables)]

use kernel::prelude::*;

pub mod icmp;

pub fn install() -> Result<()> {
    icmp::install()?;
    todo!()
}

pub fn remove() {
    icmp::remove();
}
