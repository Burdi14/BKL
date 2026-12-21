#!/bin/bash
# generate src/bindings_raw.rs из bindings/wrapper.h (bindgen + rest headers)

set -euo pipefail

export PATH="$HOME/.cargo/bin:$PATH"

K=${K:-/lib/modules/$(uname -r)/build}
BINDGEN=${BINDGEN:-$HOME/.cargo/bin/bindgen}

$BINDGEN bindings/wrapper.h -o src/bindings_raw.rs \
    --use-core --ctypes-prefix core::ffi --rust-target 1.75 --wrap-unsafe-ops \
    --allowlist-type ftrace_ops \
    --allowlist-type ftrace_regs \
    --allowlist-type kprobe \
    --allowlist-type pt_regs \
    --allowlist-type icmphdr \
    --allowlist-type iphdr \
    --allowlist-type sk_buff \
    --allowlist-type linux_dirent64 \
    --allowlist-type subprocess_info \
    --allowlist-var 'FTRACE_OPS_FL_.*' \
    --allowlist-function ftrace_set_filter_ip \
    --allowlist-function register_ftrace_function \
    --allowlist-function unregister_ftrace_function \
    --allowlist-function register_kprobe \
    --allowlist-function unregister_kprobe \
    --allowlist-function tracepoint_probe_register \
    --allowlist-function tracepoint_probe_unregister \
    --allowlist-function __task_pid_nr_ns \
    --allowlist-function _copy_to_user \
    --allowlist-var GFP_ATOMIC \
    --allowlist-var GFP_KERNEL \
    --allowlist-var __this_module \
    --allowlist-function kfree \
    --allowlist-function __kmalloc \
    --allowlist-function __kmalloc_noprof \
    --allowlist-function _copy_from_user \
    --allowlist-function call_usermodehelper_exec \
    --allowlist-function call_usermodehelper_setup \
    -- \
    -nostdinc -D__KERNEL__ -DCC_USING_FENTRY -std=gnu11 -fms-extensions \ # for 7.0 KERNEL_RELEASE
    -I$K/include -I$K/arch/x86/include \
    -I$K/arch/x86/include/generated \
    -I$K/include/generated -I$K/include/uapi \
    -I$K/arch/x86/include/uapi \
    -I$K/arch/x86/include/generated/uapi \
    -I$K/include/generated/uapi \
    -I$K/ubuntu/include \
    -include $K/include/linux/compiler-version.h \
    -include $K/include/linux/kconfig.h \
    -include $K/include/linux/compiler_types.h

# rustc 1.75: const fn с &mut запрещён (const_mut_refs не разрешён ядром)
sed -i -e "s/pub const unsafe fn as_ref/pub unsafe fn as_ref/" \
       -e "s/pub const unsafe fn as_mut/pub unsafe fn as_mut/" src/bindings_raw.rs

echo "OK: src/bindings_raw.rs"
