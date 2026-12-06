//! For tests, the crate's and the apps' interface tests: a catalog server on 127.0.0.1 that counts
//! the connections it gets, a catalog, and a temporary configuration folder.

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use crate::{FOLDER, RELEASES_PREFIX, SWITCH_FILE, Settings, Source};

/// What the server answers.
#[derive(Clone, Debug)]
pub enum Reply {
    /// HTTP 200 with this body.
    Body(Vec<u8>),
    /// These bytes as they are, head included.
    Raw(Vec<u8>),
    /// Nothing: the connection stays open with no answer.
    Silence,
}

/// A server on a free port of 127.0.0.1. It runs until the test process ends.
pub struct CatalogServer {
    port: u16,
    connections: Arc<AtomicUsize>,
}

impl CatalogServer {
    /// Serves `catalog` with HTTP 200 to every request.
    pub fn start(catalog: impl Into<String>) -> Self {
        Self::reply(Reply::Body(catalog.into().into_bytes()))
    }

    /// Answers every request with `reply`.
    pub fn reply(reply: Reply) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").expect("a free port on 127.0.0.1");
        let port = listener.local_addr().expect("the port").port();
        let connections = Arc::new(AtomicUsize::new(0));
        let counted = connections.clone();
        std::thread::spawn(move || {
            for stream in listener.incoming() {
                let Ok(stream) = stream else { continue };
                counted.fetch_add(1, Ordering::SeqCst);
                let reply = reply.clone();
                std::thread::spawn(move || answer(stream, &reply));
            }
        });
        Self { port, connections }
    }

    pub fn port(&self) -> u16 {
        self.port
    }

    /// `http://127.0.0.1:<port>/catalog/fortibyte-catalog.json`.
    pub fn url(&self) -> String {
        format!("http://127.0.0.1:{}/catalog/fortibyte-catalog.json", self.port)
    }

    /// How many connections the server accepted so far.
    pub fn connections(&self) -> usize {
        self.connections.load(Ordering::SeqCst)
    }
}

fn answer(mut stream: TcpStream, reply: &Reply) {
    let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
    let mut head = Vec::new();
    let mut byte = [0u8; 1];
    while !head.ends_with(b"\r\n\r\n") && head.len() < 64 * 1024 {
        match stream.read(&mut byte) {
            Ok(1) => head.push(byte[0]),
            _ => break,
        }
    }
    let bytes = match reply {
        Reply::Body(body) => {
            let mut bytes = format!("HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", body.len()).into_bytes();
            bytes.extend_from_slice(body);
            bytes
        }
        Reply::Raw(bytes) => bytes.clone(),
        Reply::Silence => {
            std::thread::sleep(Duration::from_secs(60));
            return;
        }
    };
    let _ = stream.write_all(&bytes);
    let _ = stream.flush();
}

/// A release page under [`RELEASES_PREFIX`] for `tag`.
pub fn release_url(tag: &str) -> String {
    format!("{RELEASES_PREFIX}tag/{tag}")
}

/// A `fortibyte-catalog-1` catalog listing one app.
pub fn catalog(id: &str, name: &str, version: &str, release_url: &str) -> String {
    serde_json::json!({
        "schema": crate::CATALOG_SCHEMA,
        "generated_at": "2026-12-06T18:00:00Z",
        "apps": [{
            "id": id,
            "name": name,
            "version": version,
            "release_url": release_url,
            "archives": {}
        }]
    })
    .to_string()
}

/// A new, empty configuration folder under the system's temporary folder, removed on drop.
pub struct TempConfig {
    path: PathBuf,
}

impl TempConfig {
    pub fn new(tag: &str) -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let n = NEXT.fetch_add(1, Ordering::SeqCst);
        let path = std::env::temp_dir().join(format!("fortibyte-update-{tag}-{}-{n}", std::process::id()));
        let _ = std::fs::remove_dir_all(&path);
        std::fs::create_dir_all(&path).expect("a temporary folder");
        Self { path }
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Writes `Fortibyte/update-check.json` with `text`.
    pub fn write_switch(&self, text: &str) {
        let folder = self.path.join(FOLDER);
        std::fs::create_dir_all(&folder).expect("the Fortibyte folder");
        std::fs::write(folder.join(SWITCH_FILE), text).expect("the switch file");
    }

    /// `{"enabled": false}`, as Fortibyte Studio writes it.
    pub fn turn_off(&self) {
        self.write_switch(r#"{"enabled": false}"#);
    }

    /// Settings that read the catalog from `server` and keep their files here.
    pub fn settings(&self, server: &CatalogServer) -> Settings {
        Settings { config_dir: Some(self.path.clone()), source: Source::Loopback(server.url()), no_check_var: false, timeout: Duration::from_secs(5) }
    }
}

impl Drop for TempConfig {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.path);
    }
}
