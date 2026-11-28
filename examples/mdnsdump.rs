//! Prints the mDNS response to a PTR query as hex (used by tools/check-mdns.py).
use porumbel::discover::answer;
use std::net::Ipv4Addr;
fn main() {
    let mut q = vec![0x12, 0x34, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0];
    for l in ["_porumbel", "_tcp", "local"] {
        q.push(l.len() as u8);
        q.extend_from_slice(l.as_bytes());
    }
    q.extend_from_slice(&[0, 0, 12, 0, 1]);
    let r = answer(&q, Ipv4Addr::new(192, 168, 1, 20), 8750, "0a1b2c3d").unwrap();
    println!(
        "{}",
        r.iter().map(|b| format!("{b:02x}")).collect::<String>()
    );
}
