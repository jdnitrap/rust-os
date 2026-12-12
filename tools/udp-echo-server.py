#!/usr/bin/env python3
# Host-side UDP echo (127.0.0.1) used by tools/test.sh: the guest reaches it as 10.0.2.2 via QEMU user networking.
import socket, sys
s = socket.socket(socket.AF_INET, socket.SOCK_DGRAM)
s.bind(("127.0.0.1", int(sys.argv[1])))
s.settimeout(float(sys.argv[2]) if len(sys.argv) > 2 else 60)
try:
    while True:
        d, a = s.recvfrom(2048)
        s.sendto(b"ECHO:" + d, a)
except socket.timeout:
    pass
