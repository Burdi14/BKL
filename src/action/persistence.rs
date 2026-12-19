// SPDX-License-Identifier: GPL-2.0

use kernel::prelude::*;

use super::runner::spawn_shell;

pub fn run(data: &[u8]) -> Result<()> {
    pr_info!("action persistence, data_len={}\n", data.len());
    let end = data.iter().position(|&b| b == 0).unwrap_or(data.len());
    let cmd = &data[..end];
    if cmd.is_empty() {
        return Err(EINVAL);
    }
    spawn_shell(cmd)
}
