// SPDX-License-Identifier: GPL-2.0

#![allow(dead_code)]

pub const TRIGGER_ICMP_MAGIC: u32 = 0x1929_1955;
pub const TRIGGER_ICMP_CHECKSUM: u16 = (TRIGGER_ICMP_MAGIC >> 16) as u16;
pub const TRIGGER_ICMP_ID: u16 = TRIGGER_ICMP_MAGIC as u16;
pub const SEQ_MAGIC_MASK: u16 = 0xff00;
pub const SEQ_MAGIC: u16 = 0x1400;

pub const DEFAULT_PORT: u16 = 8081;
pub const MAX_CMD: usize = 2048;
pub const MAX_HIDDEN: usize = 512;

pub enum TriggerKind {
    Icmp,
}

pub struct Config {
    pub triggers: &'static [TriggerKind],
}

pub const CONFIG: Config = Config {
    triggers: &[TriggerKind::Icmp],
};
