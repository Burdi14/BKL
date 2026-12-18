#!/bin/bash

set -eou pipefail

K=/usr/src/linux-headers-$(uname -r)
for D in "$HOME/BKL" "$HOME/BKL"/*/; do
  mkdir -p "$D/.vscode"
  cat > "$D/.vscode/c_cpp_properties.json" <<JEOF
{
    "configurations": [
        {
            "name": "Linux Kernel",
            "includePath": [
                "\${workspaceFolder}",
                "\${workspaceFolder}/include",
                "$K/include",
                "$K/arch/x86/include",
                "$K/arch/x86/include/generated",
                "$K/include/generated",
                "$K/include/uapi",
                "$K/arch/x86/include/uapi",
                "$K/arch/x86/include/generated/uapi",
                "$K/include/generated/uapi",
                "$K/ubuntu/include"
            ],
            "forcedInclude": [
                "$K/include/linux/kconfig.h",
                "$K/include/linux/compiler-version.h",
                "$K/include/linux/compiler_types.h"
            ],
            "defines": [ "__KERNEL__", "MODULE", "CC_USING_FENTRY" ],
            "compilerPath": "/usr/bin/gcc",
            "intelliSenseMode": "linux-gcc-x64",
            "cStandard": "gnu11",
            "browse": { "limitSymbolsToIncludedHeaders": true }
        }
    ],
    "version": 4
}
JEOF
done
