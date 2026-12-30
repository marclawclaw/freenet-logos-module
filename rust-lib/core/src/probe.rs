//! Asks a node over HTTP how it is.

use std::{
    io::{self, Read as _, Write as _},
    net::TcpStream,
    time::Duration,
};

const WAIT: Duration = Duration::from_secs(5);
/// More than any of the node's pages has.
const LONGEST: u64 = 8 << 20;

/// How many nodes the one at `address` is connected to, or `None` if no Freenet node answers there.
pub fn peers(address: &str) -> Option<usize> {
    let version = get(address, "/v1/version").ok()?;
    // Another program may have taken the port.
    let (head, _) = version.split_once("\r\n\r\n")?;
    head.to_ascii_lowercase().contains("\r\nx-freenet-node: true").then_some(())?;
    // Its own page is the only place that says this without Freenet's libraries. The tests hold it against real nodes,
    // for whenever the release that we ship changes.
    Some(get(address, "/").ok()?.matches("<tr class=\"peer-row\"").count())
}

/// The whole answer, with its headers.
fn get(address: &str, path: &str) -> io::Result<String> {
    let mut stream = TcpStream::connect(address)?;
    stream.set_read_timeout(Some(WAIT))?;
    stream.set_write_timeout(Some(WAIT))?;
    // In 1.0, because then the answer doesn't come in chunks.
    write!(stream, "GET {path} HTTP/1.0\r\nHost: {address}\r\n\r\n")?;
    let mut answer = Vec::new();
    stream.take(LONGEST).read_to_end(&mut answer)?;
    Ok(String::from_utf8_lossy(&answer).into_owned())
}
