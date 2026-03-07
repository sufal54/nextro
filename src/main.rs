mod server;
mod protocal;
mod db;
mod cursor;
mod comands;

use clap::{ Parser, arg };
use tokio::{ io::{ AsyncReadExt, AsyncWriteExt }, net::TcpStream, time::Duration };
use anyhow::Result;

#[derive(Parser)]
struct Cli {
    #[arg(short, long, default_value = "6380")]
    port: u16,
}

#[tokio::main]
async fn main() {
    let cli = Cli::parse();

    if let Err(e) = server::run(&format!("0.0.0.0:{}", cli.port)).await {
        eprintln!("server error: {:?}", e);
    }
}

// Test
#[tokio::test]
async fn test_main() -> Result<()> {
    tokio::spawn(async {
        if let Err(e) = server::run("0.0.0.0:6380").await {
            eprintln!("server error: {:?}", e);
        }
    });

    tokio::time::sleep(Duration::from_millis(200)).await;

    // let pong = ping().await?;
    // println!("PING -> {:?}", String::from_utf8_lossy(&pong));
    let ok_no_ttl = set("b", "foo", "bar").await?;
    println!("SET -> {:?}", String::from_utf8_lossy(&ok_no_ttl));

    let ok = set_with_ttl("b", "foo", "nu", 5).await?;
    println!("SET -> {:?}", String::from_utf8_lossy(&ok));

    tokio::time::sleep(Duration::from_secs(1)).await;
    // println!("GET -> {:?}", String::from_utf8_lossy(&get("a", "foo").await?));
    println!("GET -> {:?}", String::from_utf8_lossy(&get("b", "foo").await?));

    println!("DELETE -> {:?}", String::from_utf8_lossy(&delete("b", "foo").await?));

    tokio::time::sleep(Duration::from_secs(2)).await;
    // println!("GET -> {:?}", String::from_utf8_lossy(&get("a", "foo").await?));
    println!("GET -> {:?}", String::from_utf8_lossy(&get("b", "foo").await?));

    tokio::time::sleep(Duration::from_secs(3)).await;
    // println!("GET -> {:?}", String::from_utf8_lossy(&get("a", "foo").await?));
    println!("GET -> {:?}", String::from_utf8_lossy(&get("b", "foo").await?));

    Ok(())
}

async fn send_frame(cmd: u8, flags: u8, payload: &[u8], ttl: Option<u32>) -> Result<Vec<u8>> {
    let mut buf = Vec::new();

    // header
    buf.push(1);
    buf.push(flags);
    buf.push(cmd);
    buf.extend_from_slice(&(payload.len() as u32).to_le_bytes());

    // payload
    buf.extend_from_slice(payload);

    // optional TTL
    if let Some(ttl) = ttl {
        buf.extend_from_slice(&ttl.to_le_bytes());
    }

    let mut stream = TcpStream::connect("127.0.0.1:6380").await?;
    stream.write_all(&buf).await?;

    let mut resp = vec![0u8; 1024];
    let n = stream.read(&mut resp).await?;

    resp.truncate(n);
    Ok(resp)
}

async fn set(db: &str, key: &str, value: &str) -> Result<Vec<u8>> {
    let mut payload = Vec::new();

    payload.extend_from_slice(&(db.len() as u16).to_le_bytes());
    payload.extend_from_slice(db.as_bytes());

    payload.extend_from_slice(&(key.len() as u16).to_le_bytes());
    payload.extend_from_slice(key.as_bytes());

    payload.extend_from_slice(value.as_bytes());

    send_frame(0x02, 0x01, &payload, None).await
}

async fn set_with_ttl(db: &str, key: &str, value: &str, ttl_secs: u32) -> Result<Vec<u8>> {
    let mut payload = Vec::new();

    payload.extend_from_slice(&(db.len() as u16).to_le_bytes());
    payload.extend_from_slice(db.as_bytes());

    payload.extend_from_slice(&(key.len() as u16).to_le_bytes());
    payload.extend_from_slice(key.as_bytes());

    payload.extend_from_slice(value.as_bytes());

    send_frame(0x02, 0x03, &payload, Some(ttl_secs)).await
}

async fn get(db: &str, key: &str) -> Result<Vec<u8>> {
    let mut payload = Vec::new();

    payload.extend_from_slice(&(db.len() as u16).to_le_bytes());
    payload.extend_from_slice(db.as_bytes());

    payload.extend_from_slice(&(key.len() as u16).to_le_bytes());
    payload.extend_from_slice(key.as_bytes());

    send_frame(0x03, 0x02, &payload, None).await
}

async fn delete(db: &str, key: &str) -> Result<Vec<u8>> {
    let mut payload = Vec::new();

    payload.extend_from_slice(&(db.len() as u16).to_le_bytes());
    payload.extend_from_slice(db.as_bytes());

    payload.extend_from_slice(&(key.len() as u16).to_le_bytes());
    payload.extend_from_slice(key.as_bytes());

    send_frame(0x04, 0x00, &payload, None).await
}
