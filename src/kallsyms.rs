use core::ffi::{c_char, c_ulong};
use core::sync::atomic::{AtomicUsize, Ordering};

use kernel::c_str;
use kernel::error::code;
use kernel::error::Error;
use kernel::prelude::*;
use kernel::str::CStr;

use crate::raw::{kprobe, register_kprobe, unregister_kprobe};

type KallsymsLookupName = unsafe extern "C" fn(name: *const c_char) -> c_ulong;

static LOOKUP: AtomicUsize = AtomicUsize::new(0);

struct KprobeGuard(*mut kprobe);

impl Drop for KprobeGuard {
    fn drop(&mut self) {
        // SAFETY: self.0 points to the kprobe successfully registered in init().
        unsafe { unregister_kprobe(self.0) }
    }
}

pub fn init() -> Result<()> {
    // SAFETY: kprobe is zero-initialized and filled with a static symbol_name;
    // register/unregister are paired by KprobeGuard.
    unsafe {
        let mut kp: kprobe = core::mem::zeroed();
        kp.symbol_name = c_str!("kallsyms_lookup_name").as_char_ptr();

        let ret = register_kprobe(&mut kp);
        if ret != 0 {
            pr_err!(
                "kallsyms: register_kprobe(kallsyms_lookup_name) = {}\n",
                ret
            );
            return Err(Error::from_errno(ret));
        }
        let guard = KprobeGuard(&mut kp);
        let addr = kp.addr as usize;
        drop(guard);

        LOOKUP.store(addr, Ordering::Relaxed);
    }
    Ok(())
}

pub fn resolve_sym(name: &CStr) -> Option<u64> {
    let addr = LOOKUP.load(Ordering::Relaxed);
    if addr == 0 {
        return None;
    }
    let f: KallsymsLookupName = unsafe { core::mem::transmute(addr) };

    let sym = unsafe { f(name.as_char_ptr()) } as u64;
    (sym != 0).then_some(sym)
}

fn dump(sym: &CStr) {
    match resolve_sym(sym) {
        Some(addr) => pr_info!("kallsyms {} = {:#x}\n", sym, addr),
        None => pr_err!("kallsyms {} = not found\n", sym),
    }
}

pub fn check() -> Result<()> {
    let expected = LOOKUP.load(Ordering::Relaxed) as u64;
    let addr = resolve_sym(c_str!("kallsyms_lookup_name")).ok_or(EINVAL)?;

    if expected == addr {
        dump(c_str!("init_task"));
        dump(c_str!("icmp_rcv"));
        dump(c_str!("__x64_sys_kill"));
        Ok(())
    } else {
        Err(code::EINVAL)
    }
}
