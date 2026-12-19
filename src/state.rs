// SPDX-License-Identifier: GPL-2.0

#![allow(dead_code)]

use core::sync::atomic::{AtomicUsize, Ordering};

const MAX_HIDDEN: usize = 512;

static HIDDEN: [AtomicUsize; MAX_HIDDEN] = {
    #[allow(clippy::declare_interior_mutable_const)]
    const ZERO: AtomicUsize = AtomicUsize::new(0);
    [ZERO; MAX_HIDDEN]
};

fn slot(idx: usize) -> Option<usize> {
    if idx >= MAX_HIDDEN {
        return None;
    }
    let pid = HIDDEN[idx].load(Ordering::Relaxed);
    (pid != 0).then_some(pid)
}

pub fn add(pid: usize) {
    if pid == 0 {
        return;
    }
    for i in 0..MAX_HIDDEN {
        if HIDDEN[i].load(Ordering::Relaxed) == pid {
            return;
        }
    }
    for i in 0..MAX_HIDDEN {
        if HIDDEN[i]
            .compare_exchange(0, pid, Ordering::Relaxed, Ordering::Relaxed)
            .is_ok()
        {
            return;
        }
    }
}

pub fn remove(pid: usize) {
    for i in 0..MAX_HIDDEN {
        if HIDDEN[i].load(Ordering::Relaxed) == pid {
            HIDDEN[i].store(0, Ordering::Relaxed);
        }
    }
}

pub fn clear() {
    for i in 0..MAX_HIDDEN {
        HIDDEN[i].store(0, Ordering::Relaxed);
    }
}

pub fn is_hidden(pid: usize) -> bool {
    (0..MAX_HIDDEN).any(|i| slot(i) == Some(pid))
}

pub fn count() -> usize {
    (0..MAX_HIDDEN).filter(|&i| slot(i).is_some()).count()
}

pub fn snapshot() -> impl Iterator<Item = usize> {
    (0..MAX_HIDDEN).filter_map(|i| slot(i))
}
