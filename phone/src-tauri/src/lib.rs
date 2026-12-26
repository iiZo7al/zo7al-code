//! The phone's half of Zo7al Code: a remote for the app on the person's computer. Everything it shows is in `remote.html`;
//! this only carries sealed messages to a computer on the same network, which a page may not do by itself.
use std::{net::SocketAddrV4, time::Duration};
use tokio::{io::{AsyncReadExt, AsyncWriteExt}, net::TcpStream};

const MOST: u64 = 4_000_000;

/// Hands one sealed message to a computer on this network and returns its sealed answer.
#[tauri::command]
async fn near(at: String, body: String) -> Result<String, String> {
    let to: SocketAddrV4 = at.parse().map_err(|_| "address")?;
    // home and office networks only
    if !to.ip().is_private() || body.len() > 200_000 {
        return Err("address".into());
    }
    let off = |_| "off".to_owned();
    let mut s = tokio::time::timeout(Duration::from_secs(2), TcpStream::connect(to)).await.map_err(|_| "off")?.map_err(off)?;
    let go = async {
        s.write_all(format!("POST /api HTTP/1.1\r\nhost: {to}\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}", body.len()).as_bytes()).await.map_err(off)?;
        let mut all = Vec::new();
        s.take(MOST).read_to_end(&mut all).await.map_err(off)?;
        let text = String::from_utf8(all).map_err(|_| "off")?;
        let (head, body) = text.split_once("\r\n\r\n").ok_or("off")?;
        if head.starts_with("HTTP/1.1 200") { Ok(body.to_owned()) } else { Err("bad".to_owned()) }
    };
    tokio::time::timeout(Duration::from_secs(25), go).await.map_err(|_| "off")?
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let b = tauri::Builder::default();
    #[cfg(mobile)]
    let b = b.plugin(tauri_plugin_barcode_scanner::init());
    b.invoke_handler(tauri::generate_handler![near]).run(tauri::generate_context!()).expect("the app could not start");
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_a_home_network_is_reached() {
        let go = |a: &str| tauri::async_runtime::block_on(near(a.into(), "{}".into()));
        for a in ["8.8.8.8:80", "127.0.0.1:80", "example.com:80", "169.254.169.254:80", "x"] {
            assert_eq!(go(a), Err("address".into()), "{a}");
        }
    }
}
