//! With the real program, from the archive in FREENET_ARCHIVE. `live.sh` runs these where only this computer can be reached.

use freenet_node::{Node, State, Status};
use std::{
    fs,
    io::Write as _,
    net::{TcpStream, UdpSocket},
    path::PathBuf,
    process::{Command, Stdio},
    thread::sleep,
    time::{Duration, Instant},
};

fn archive() -> PathBuf {
    std::env::var_os("FREENET_ARCHIVE").expect("FREENET_ARCHIVE").into()
}

fn until(node: &Node, what: &str, ok: impl Fn(&Status) -> bool) -> Status {
    let end = Instant::now() + Duration::from_secs(90);
    loop {
        let status = node.status();
        if ok(&status) {
            return status;
        }
        assert!(Instant::now() < end, "never {what}: {status:?}");
        sleep(Duration::from_millis(100));
    }
}

/// The public key of the private one that a node made for itself.
fn public_key(dir: &std::path::Path) -> String {
    let key = fs::read_to_string(dir.join("data/secrets/transport_keypair")).unwrap();
    let der = format!("302e020100300506032b656e04220420{}", key.trim());
    let bytes: Vec<u8> = (0..der.len()).step_by(2).map(|i| u8::from_str_radix(&der[i..i + 2], 16).unwrap()).collect();
    let mut openssl = Command::new("openssl")
        .args(["pkey", "-inform", "DER", "-pubout", "-outform", "DER"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    openssl.stdin.take().unwrap().write_all(&bytes).unwrap();
    let out = openssl.wait_with_output().unwrap().stdout;
    out[out.len() - 32..].iter().map(|b| format!("{b:02x}")).collect()
}

#[test]
#[ignore = "needs a real node"]
fn two_nodes_find_each_other() {
    let (a, b) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    let port = UdpSocket::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
    let own = format!("--skip-load-from-network\n--is-gateway\n--network-address\n127.0.0.1\n--network-port\n{port}\n");
    fs::write(a.path().join("test-arguments"), format!("{own}--public-network-address\n127.0.0.1\n--public-network-port\n{port}\n"))
        .unwrap();
    let gateway = Node::new(&archive(), a.path(), || ());
    gateway.start("test");
    let status = until(&gateway, "running", |s| s.state == State::Running);
    assert_eq!((status.peers, status.problem), (Some(0), None));

    let other = format!("--skip-load-from-network\n--network-address\n127.0.0.1\n--gateway\n127.0.0.1:{port},{}\n", public_key(a.path()));
    fs::write(b.path().join("test-arguments"), other).unwrap();
    let node = Node::new(&archive(), b.path(), || ());
    node.start("test");
    until(&node, "connected", |s| s.peers == Some(1));
    until(&gateway, "connected", |s| s.peers == Some(1));

    // The version that we say it is, and gone when nobody needs it.
    let address = node.status().address.unwrap();
    let version = String::from_utf8(
        Command::new(b.path().join("program").join(freenet_node::VERSION).join("freenet")).arg("--version").output().unwrap().stdout,
    )
    .unwrap();
    assert!(version.contains(&format!("version: {} ", freenet_node::VERSION)), "{version}");
    node.stop("test");
    until(&node, "stopped", |s| s.state == State::Stopped);
    TcpStream::connect(address).unwrap_err();
    // It is the same node when it comes back.
    let key = public_key(b.path());
    node.start("test");
    until(&node, "connected again", |s| s.peers == Some(1));
    assert_eq!(public_key(b.path()), key);

    // When it crashes, nobody is sent to its old address for long.
    let old = node.status().address;
    sleep(Duration::from_millis(500));
    let program = format!("^{}/program/", b.path().display());
    assert!(Command::new("pkill").args(["-9", "-f", &program]).status().unwrap().success());
    sleep(Duration::from_millis(500));
    assert_ne!(node.status().address, old);
    until(&node, "connected after a crash", |s| s.peers == Some(1) && s.address != old);
}

#[test]
#[ignore = "needs a real node"]
fn without_a_network_it_says_so() {
    let dir = tempfile::tempdir().unwrap();
    let node = Node::new(&archive(), dir.path(), || ());
    node.start("test");
    let status = until(&node, "failed", |s| s.problem.is_some());
    assert!(status.problem.as_ref().unwrap().contains("gateway"), "{status:?}");
}
