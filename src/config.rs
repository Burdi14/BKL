pub const TRIGGER_ICMP_MAGIC: u32 = 0x1929_1955;
pub const TRIGGER_ICMP_CHECKSUM: u16 = (TRIGGER_ICMP_MAGIC >> 16) as u16;
pub const TRIGGER_ICMP_ID: u16 = TRIGGER_ICMP_MAGIC as u16;

pub enum TriggerKind {
    Icmp,
}

pub struct Config {
    pub triggers: &'static [TriggerKind],
}

pub const CONFIG: Config = Config {
    triggers: &[TriggerKind::Icmp],
};
