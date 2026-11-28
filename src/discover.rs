//! Letting the phone find this computer without anybody typing an address.
//!
//! * **Beacon** — every few seconds a small UDP broadcast `PORUMBEL1 <id> <port>` goes out
//!   on port 8751. The Android companion app listens for it (matching the `<id>` it was
//!   paired with); the sender's address is the computer's address. Nothing secret is in it.
//! * **mDNS** — best effort: answers `porumbel.local` and the service `_porumbel._tcp` so
//!   that WebDAV apps can use a name that survives a change of IP address. Without
//!   libraries a program cannot share port 5353 with the system's own mDNS service, so on
//!   many desktops this part simply cannot start; the beacon does not depend on it.

use crate::hub::Hub;
use std::net::{IpAddr, Ipv4Addr, SocketAddr, UdpSocket};
use std::sync::Arc;
use std::time::Duration;

pub const BEACON_PORT: u16 = 8751;
const MDNS_ADDR: Ipv4Addr = Ipv4Addr::new(224, 0, 0, 251);
const MDNS_PORT: u16 = 5353;
pub const HOST: &str = "porumbel.local";
pub const SERVICE: &str = "_porumbel._tcp.local";

pub fn beacon_payload(id: &str, port: u16) -> String {
    format!("PORUMBEL1 {id} {port}\n")
}

/// `(id, port)` from a beacon, if it is one.
pub fn parse_beacon(data: &[u8]) -> Option<(String, u16)> {
    let t = std::str::from_utf8(data).ok()?;
    let mut p = t.split_whitespace();
    if p.next()? != "PORUMBEL1" {
        return None;
    }
    let id = p.next()?;
    if id.len() != 8 || !id.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let port = p.next()?.parse().ok()?;
    if p.next().is_some() {
        return None;
    }
    Some((id.to_string(), port))
}

// ---------------------------------------------------------------------------
// mDNS (RFC 6762) — just enough of the DNS wire format
// ---------------------------------------------------------------------------

fn put_name(out: &mut Vec<u8>, name: &str) {
    for label in name.split('.').filter(|l| !l.is_empty()) {
        let b = label.as_bytes();
        out.push(b.len().min(63) as u8);
        out.extend_from_slice(&b[..b.len().min(63)]);
    }
    out.push(0);
}

/// Read a (possibly compressed) name at `pos`; returns the dotted name (lower case) and
/// the position after it. At most 16 compression jumps.
fn read_name(msg: &[u8], mut pos: usize) -> Option<(String, usize)> {
    let mut name = String::new();
    let mut end: Option<usize> = None;
    let mut jumps = 0;
    loop {
        let len = *msg.get(pos)? as usize;
        if len == 0 {
            pos += 1;
            break;
        }
        if len & 0xC0 == 0xC0 {
            let lo = *msg.get(pos + 1)? as usize;
            if end.is_none() {
                end = Some(pos + 2);
            }
            pos = ((len & 0x3F) << 8) | lo;
            jumps += 1;
            if jumps > 16 {
                return None;
            }
            continue;
        }
        if len > 63 {
            return None;
        }
        let label = msg.get(pos + 1..pos + 1 + len)?;
        if !name.is_empty() {
            name.push('.');
        }
        name.push_str(&String::from_utf8_lossy(label).to_ascii_lowercase());
        if name.len() > 255 {
            return None;
        }
        pos += 1 + len;
    }
    Some((name, end.unwrap_or(pos)))
}

fn rr(out: &mut Vec<u8>, name: &str, typ: u16, class: u16, ttl: u32, data: &[u8]) {
    put_name(out, name);
    out.extend_from_slice(&typ.to_be_bytes());
    out.extend_from_slice(&class.to_be_bytes());
    out.extend_from_slice(&ttl.to_be_bytes());
    out.extend_from_slice(&(data.len() as u16).to_be_bytes());
    out.extend_from_slice(data);
}

fn instance(id: &str) -> String {
    format!("porumbel-{id}.{SERVICE}")
}

/// The response to a query packet, or `None` if it asks about nothing of ours.
/// `legacy_id` is the query id to echo for unicast (non-5353) queries, 0 otherwise.
pub fn answer(query: &[u8], ip: Ipv4Addr, port: u16, id: &str) -> Option<Vec<u8>> {
    if query.len() < 12 || query[2] & 0x80 != 0 {
        return None; // too short, or itself a response
    }
    let qd = u16::from_be_bytes([query[4], query[5]]) as usize;
    if qd == 0 || qd > 16 {
        return None;
    }
    let (mut want_a, mut want_ptr, mut want_srv, mut want_txt) = (false, false, false, false);
    let inst = instance(id);
    let mut pos = 12;
    for _ in 0..qd {
        let (name, p) = read_name(query, pos)?;
        let typ = u16::from_be_bytes([*query.get(p)?, *query.get(p + 1)?]);
        pos = p + 4;
        let any = typ == 255;
        if name == HOST && (typ == 1 || any) {
            want_a = true;
        }
        if name == SERVICE && (typ == 12 || any) {
            want_ptr = true;
            want_srv = true;
            want_txt = true;
            want_a = true;
        }
        if name == inst && (typ == 33 || typ == 16 || any) {
            want_srv = true;
            want_txt = true;
            want_a = true;
        }
    }
    if !(want_a || want_ptr || want_srv || want_txt) {
        return None;
    }
    let rec_ptr = || {
        let mut d = Vec::new();
        put_name(&mut d, &inst);
        let mut b = Vec::new();
        rr(&mut b, SERVICE, 12, 1, 120, &d);
        b
    };
    let rec_srv = || {
        let mut d = vec![0, 0, 0, 0];
        d.extend_from_slice(&port.to_be_bytes());
        put_name(&mut d, HOST);
        let mut b = Vec::new();
        rr(&mut b, &inst, 33, 0x8001, 120, &d);
        b
    };
    let rec_txt = || {
        let t = format!("id={id}");
        let mut d = vec![t.len() as u8];
        d.extend_from_slice(t.as_bytes());
        let mut b = Vec::new();
        rr(&mut b, &inst, 16, 0x8001, 120, &d);
        b
    };
    let rec_a = || {
        let mut b = Vec::new();
        rr(&mut b, HOST, 1, 0x8001, 120, &ip.octets());
        b
    };
    // a PTR question gets the PTR as the answer and SRV/TXT/A as additional records
    let (answers, extras): (Vec<Vec<u8>>, Vec<Vec<u8>>) = if want_ptr {
        (vec![rec_ptr()], vec![rec_srv(), rec_txt(), rec_a()])
    } else {
        let mut v = Vec::new();
        if want_srv {
            v.push(rec_srv());
        }
        if want_txt {
            v.push(rec_txt());
        }
        if want_a {
            v.push(rec_a());
        }
        (v, Vec::new())
    };
    let mut out = vec![query[0], query[1], 0x84, 0x00, 0, 0];
    out.extend_from_slice(&(answers.len() as u16).to_be_bytes());
    out.extend_from_slice(&[0, 0]);
    out.extend_from_slice(&(extras.len() as u16).to_be_bytes());
    for r in answers.iter().chain(extras.iter()) {
        out.extend_from_slice(r);
    }
    Some(out)
}

/// An unsolicited announcement: the same records a PTR query would get.
pub fn announcement(ip: Ipv4Addr, port: u16, id: &str) -> Vec<u8> {
    let mut q = vec![0u8; 12];
    q[5] = 1;
    put_name(&mut q, SERVICE);
    q.extend_from_slice(&[0, 12, 0, 1]);
    let mut a = answer(&q, ip, port, id).unwrap_or_default();
    if a.len() >= 2 {
        a[0] = 0;
        a[1] = 0;
    }
    a
}

fn v4(ip: &IpAddr) -> Option<Ipv4Addr> {
    match ip {
        IpAddr::V4(a) => Some(*a),
        _ => None,
    }
}

fn same_net(a: Ipv4Addr, b: Ipv4Addr) -> bool {
    a.octets()[..3] == b.octets()[..3]
}

fn beacon_loop(hub: Arc<Hub>) {
    let payload_port = hub.port.load(std::sync::atomic::Ordering::Relaxed);
    let payload = beacon_payload(&hub.id, payload_port);
    loop {
        for ip in crate::util::lan_ips().iter().filter_map(v4) {
            if let Ok(s) = UdpSocket::bind((ip, 0)) {
                let _ = s.set_broadcast(true);
                let o = ip.octets();
                for dst in [Ipv4Addr::BROADCAST, Ipv4Addr::new(o[0], o[1], o[2], 255)] {
                    let _ = s.send_to(payload.as_bytes(), SocketAddr::from((dst, BEACON_PORT)));
                }
            }
        }
        std::thread::sleep(Duration::from_secs(4));
    }
}

fn mdns_loop(hub: Arc<Hub>) {
    let sock = match UdpSocket::bind(("0.0.0.0", MDNS_PORT)) {
        Ok(s) => s,
        Err(e) => {
            hub.log(format!(
                "mDNS: port {MDNS_PORT} is taken ({e}); the name {HOST} is not announced (the beacon still works)"
            ));
            return;
        }
    };
    let ips: Vec<Ipv4Addr> = crate::util::lan_ips().iter().filter_map(v4).collect();
    let mut joined = 0;
    for ip in &ips {
        if sock.join_multicast_v4(&MDNS_ADDR, ip).is_ok() {
            joined += 1;
        }
    }
    if joined == 0 {
        return;
    }
    let _ = sock.set_read_timeout(Some(Duration::from_secs(2)));
    let port = hub.port.load(std::sync::atomic::Ordering::Relaxed);
    hub.log(format!("mDNS: answering for {HOST}"));
    let mut last = std::time::Instant::now() - Duration::from_secs(3600);
    let mut buf = [0u8; 1500];
    loop {
        if last.elapsed() > Duration::from_secs(60) {
            last = std::time::Instant::now();
            for ip in &ips {
                let pkt = announcement(*ip, port, &hub.id);
                let _ = sock.send_to(&pkt, (MDNS_ADDR, MDNS_PORT));
            }
        }
        match sock.recv_from(&mut buf) {
            Ok((n, from)) => {
                let me = match from.ip() {
                    IpAddr::V4(f) => ips
                        .iter()
                        .copied()
                        .find(|i| same_net(*i, f))
                        .or(ips.first().copied()),
                    _ => None,
                };
                let Some(me) = me else { continue };
                if let Some(resp) = answer(&buf[..n], me, port, &hub.id) {
                    if from.port() == MDNS_PORT {
                        let _ = sock.send_to(&resp, (MDNS_ADDR, MDNS_PORT));
                    } else {
                        // "legacy" unicast query: answer the asker directly
                        let _ = sock.send_to(&resp, from);
                    }
                }
            }
            Err(_) => continue, // timeout
        }
    }
}

/// Start the beacon and the mDNS responder (background threads).
pub fn start(hub: Arc<Hub>) {
    if !hub.cfg.discover || !hub.cfg.serve {
        return;
    }
    let h = hub.clone();
    std::thread::spawn(move || beacon_loop(h));
    std::thread::spawn(move || mdns_loop(hub));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn query(name: &str, typ: u16) -> Vec<u8> {
        let mut q = vec![0x12, 0x34, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0];
        put_name(&mut q, name);
        q.extend_from_slice(&typ.to_be_bytes());
        q.extend_from_slice(&[0, 1]);
        q
    }

    #[test]
    fn beacon_round_trip_and_rejects() {
        let p = beacon_payload("0a1b2c3d", 8750);
        assert_eq!(parse_beacon(p.as_bytes()), Some(("0a1b2c3d".into(), 8750)));
        for bad in [
            "PORUMBEL1 xyz 8750",
            "PORUMBEL1 0a1b2c3d",
            "PORUMBEL1 0a1b2c3d 99999",
            "PORUMBEL2 0a1b2c3d 80",
            "PORUMBEL1 0a1b2c3d 80 extra",
            "",
        ] {
            assert_eq!(parse_beacon(bad.as_bytes()), None, "{bad}");
        }
    }

    #[test]
    fn a_record_for_the_host_name() {
        let ip = Ipv4Addr::new(192, 168, 1, 20);
        let r = answer(&query("porumbel.local", 1), ip, 8750, "0a1b2c3d").unwrap();
        assert_eq!(&r[..2], &[0x12, 0x34]);
        assert_eq!(r[2] & 0x80, 0x80, "must be a response");
        assert_eq!(u16::from_be_bytes([r[6], r[7]]), 1, "one answer");
        assert_eq!(&r[r.len() - 4..], &ip.octets());
    }

    #[test]
    fn service_query_gets_ptr_with_srv_txt_a() {
        let r = answer(
            &query("_porumbel._tcp.local", 12),
            Ipv4Addr::new(10, 0, 0, 5),
            8750,
            "0a1b2c3d",
        )
        .unwrap();
        assert_eq!(u16::from_be_bytes([r[6], r[7]]), 1, "PTR is the answer");
        assert_eq!(
            u16::from_be_bytes([r[10], r[11]]),
            3,
            "SRV, TXT, A ride along"
        );
        let text = String::from_utf8_lossy(&r).to_string();
        assert!(text.contains("id=0a1b2c3d"));
    }

    #[test]
    fn ignores_other_names_responses_and_junk() {
        let ip = Ipv4Addr::new(10, 0, 0, 5);
        assert!(answer(&query("example.local", 1), ip, 1, "0a1b2c3d").is_none());
        let mut resp = query("porumbel.local", 1);
        resp[2] = 0x84;
        assert!(answer(&resp, ip, 1, "0a1b2c3d").is_none());
        assert!(answer(&[0; 5], ip, 1, "0a1b2c3d").is_none());
        // a compression loop must not hang or panic
        let mut evil = vec![0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0];
        evil.extend_from_slice(&[0xC0, 12, 0, 1, 0, 1]);
        assert!(answer(&evil, ip, 1, "0a1b2c3d").is_none());
        // truncated question
        let q = query("porumbel.local", 1);
        assert!(answer(&q[..q.len() - 3], ip, 1, "0a1b2c3d").is_none());
    }

    #[test]
    fn announcement_has_zero_id() {
        let a = announcement(Ipv4Addr::new(10, 0, 0, 5), 8750, "0a1b2c3d");
        assert_eq!(&a[..2], &[0, 0]);
        assert!(a.len() > 40);
    }
}
