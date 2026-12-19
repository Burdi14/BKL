// SPDX-License-Identifier: GPL-2.0

pub const TARGET_ICMP_CHECKSUM: u16 = 0x1929;

pub enum TriggerKind {
    Icmp,
}

pub struct Config {
    pub triggers: &'static [TriggerKind],
}

pub const CONFIG: Config = Config {
    triggers: &[TriggerKind::Icmp],
};
