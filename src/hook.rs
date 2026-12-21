#![allow(dead_code)]

use core::ffi::{c_ulong, c_void};
use core::mem::offset_of;
use core::ptr;
use core::sync::atomic::{AtomicUsize, Ordering};

use kernel::c_str;
use kernel::prelude::*;
use kernel::str::CStr;

use crate::kallsyms;
use crate::raw::{
    __this_module, ftrace_ops, ftrace_regs, ftrace_set_filter_ip, pt_regs,
    register_ftrace_function, unregister_ftrace_function, FTRACE_OPS_FL_IPMODIFY,
    FTRACE_OPS_FL_RECURSION, FTRACE_OPS_FL_SAVE_REGS,
};

static MODULE_TEXT_ADDR: AtomicUsize = AtomicUsize::new(0);

pub fn init() -> Result<()> {
    let addr = kallsyms::resolve_sym(c_str!("__module_text_address")).ok_or(ENOENT)?;
    MODULE_TEXT_ADDR.store(addr as usize, Ordering::Relaxed);
    Ok(())
}

unsafe fn is_own_module(parent_ip: c_ulong) -> bool {
    let addr = MODULE_TEXT_ADDR.load(Ordering::Relaxed);
    if addr == 0 {
        return false;
    }
    // SAFETY: addr is the non-null address of __module_text_address from kallsyms.
    let f: unsafe extern "C" fn(c_ulong) -> *const c_void = unsafe { core::mem::transmute(addr) };
    let module = unsafe { f(parent_ip) };
    let this = unsafe { ptr::addr_of!(__this_module) } as *const c_void;
    module == this
}

// SAFETY: ftrace calls this with valid ops and ftrace_regs pointers while the hook is registered.
#[inline(never)]
unsafe extern "C" fn fh_thunk(
    _ip: c_ulong,
    parent_ip: c_ulong,
    ops: *mut ftrace_ops,
    fregs: *mut ftrace_regs,
) {
    // SAFETY: endbr64 has no operands or memory effects; needed for CET IBT landing pad.
    unsafe { core::arch::asm!("endbr64") };
    // SAFETY: ops points to FtraceHook.ops registered by install; subtract the known field offset.
    let hook = unsafe { (ops as *mut u8).sub(offset_of!(FtraceHook, ops)) } as *mut FtraceHook;
    // SAFETY: parent_ip is a valid text address; is_own_module only reads MODULE_TEXT_ADDR.
    if unsafe { is_own_module(parent_ip) } {
        return;
    }
    // SAFETY: on x86 ftrace_regs starts with pt_regs and SAVE_REGS fills it.
    let regs = unsafe { &mut *(fregs as *mut pt_regs) };
    // SAFETY: hook was found from ops and its replacement pointer is set in install().
    regs.ip = unsafe { (*hook).replacement as c_ulong };
}

#[repr(C)]
pub struct FtraceHook {
    pub name: &'static CStr,
    pub replacement: *const c_void,
    pub address: c_ulong,
    pub ops: ftrace_ops,
}

impl FtraceHook {
    pub const fn new(name: &'static CStr) -> Self {
        Self {
            name,
            replacement: ptr::null(),
            address: 0,
            // SAFETY: ftrace_ops is a plain kernel struct; zeroed is a valid initial state
            // and install() fills func/flags before registering.
            ops: unsafe { core::mem::zeroed() },
        }
    }

    pub fn install(&mut self, replacement: *const c_void) -> Result<()> {
        let addr = kallsyms::resolve_sym(self.name).ok_or(ENOENT)?;
        self.address = addr as c_ulong;
        self.replacement = replacement;

        self.ops.func = Some(fh_thunk);
        self.ops.flags =
            (FTRACE_OPS_FL_SAVE_REGS | FTRACE_OPS_FL_RECURSION | FTRACE_OPS_FL_IPMODIFY) as c_ulong;

        // SAFETY: self is a live FtraceHook, self.ops is initialized, and self.address
        // is a resolved kernel function address; ftrace owns the registration state.
        unsafe {
            if ftrace_set_filter_ip(ptr::addr_of_mut!(self.ops), self.address, 0, 0) != 0 {
                return Err(EINVAL);
            }
            let r = register_ftrace_function(ptr::addr_of_mut!(self.ops));
            if r != 0 {
                ftrace_set_filter_ip(ptr::addr_of_mut!(self.ops), self.address, 1, 0);
                return Err(EINVAL);
            }
        }
        Ok(())
    }

    pub fn remove(&mut self) {
        if self.address == 0 {
            return;
        }
        // SAFETY: self.ops is currently registered by install(); removing the filter
        // and unregistering use the same live ops pointer.
        unsafe {
            unregister_ftrace_function(ptr::addr_of_mut!(self.ops));
            ftrace_set_filter_ip(ptr::addr_of_mut!(self.ops), self.address, 1, 0);
        }
        self.address = 0;
    }
}
