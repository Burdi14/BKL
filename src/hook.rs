
#![allow(dead_code, unused_variables)]

use core::ffi::{c_char, c_ulong, c_void};

use kernel::prelude::*;

use crate::raw::{ftrace_ops, ftrace_regs};

#[repr(C)]
pub struct FtraceHook {
    pub name: *const c_char,
    pub replacement: *const c_void,
    pub address: c_ulong,
    pub ops: ftrace_ops,
}
