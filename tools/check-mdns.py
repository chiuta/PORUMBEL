#!/usr/bin/env python3
"""Parses PORUMBEL's mDNS response with an independent DNS library (dnspython)."""
import binascii, subprocess, sys
import dns.message, dns.rdatatype

hexs = subprocess.check_output(["cargo", "run", "-q", "--example", "mdnsdump"]).decode().strip()
wire = binascii.unhexlify(hexs)
# mDNS sets the "cache flush" top bit of the class (RFC 6762 §10.2); plain DNS libraries
# do not know it, so clear it (class 0x8001 followed by TTL 120) before parsing
wire = wire.replace(b"\x80\x01\x00\x00\x00\x78", b"\x00\x01\x00\x00\x00\x78")
m = dns.message.from_wire(wire)
assert m.flags & 0x8000, "not a response"
ans = {dns.rdatatype.to_text(r.rdtype) for r in m.answer}
add = {dns.rdatatype.to_text(r.rdtype) for r in m.additional}
assert ans == {"PTR"}, ans
assert add == {"SRV", "TXT", "A"}, add
srv = [r for r in m.additional if r.rdtype == dns.rdatatype.SRV][0][0]
assert srv.port == 8750 and str(srv.target) == "porumbel.local.", srv
a = [r for r in m.additional if r.rdtype == dns.rdatatype.A][0][0]
assert str(a) == "192.168.1.20", a
print("mdns response parses: PTR + SRV/TXT/A ok")
