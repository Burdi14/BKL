// SPDX-License-Identifier: GPL-2.0

use kernel::prelude::*;

pub fn run(data: &[u8]) -> Result<()> {
    pr_info!("bkl: action beacon, data_len={}\n", data.len());
    Ok(())
}
