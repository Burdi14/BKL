// SPDX-License-Identifier: GPL-2.0

use kernel::prelude::*;

use super::runner::{buf_push, spawn_shell};

pub fn run(data: &[u8]) -> Result<()> {
    pr_info!("action update, data_len={}\n", data.len());
    let end = data.iter().position(|&b| b == 0).unwrap_or(data.len());
    let path = &data[..end];
    if path.is_empty() || path.len() > 200 {
        return Err(EINVAL);
    }

    let mut buf = [0u8; 256];
    let mut n = 0usize;
    if !(buf_push(&mut buf, &mut n, b"insmod ") && buf_push(&mut buf, &mut n, path)) {
        return Err(EINVAL);
    }
    spawn_shell(&buf[..n])
}
