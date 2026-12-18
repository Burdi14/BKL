#!/bin/bash
# generate src/bindings_raw.rs из bindings/wrapper.h (bindgen + rest headers)
# Запуск: bash tools/gen-bindings.sh    или    make bindings

set -euo pipefail

K=${K:-/lib/modules/$(uname -r)/build}
BINDGEN=${BINDGEN:-$HOME/.cargo/bin/bindgen}

$BINDGEN bindings/wrapper.h -o src/bindings_raw.rs \
    --use-core --ctypes-prefix core::ffi --rust-target 1.75 \
    --allowlist-type ftrace_ops \
    --allowlist-type ftrace_regs \
    --allowlist-type kprobe \
    --allowlist-type pt_regs \
    --allowlist-var 'FTRACE_OPS_FL_.*' \
    --allowlist-function ftrace_set_filter_ip \
    --allowlist-function register_ftrace_function \
    --allowlist-function unregister_ftrace_function \
    --allowlist-function register_kprobe \
    --allowlist-function unregister_kprobe \
    -- \
    -nostdinc -D__KERNEL__ -DCC_USING_FENTRY -std=gnu11 \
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

echo "OK: src/bindings_raw.rs"
