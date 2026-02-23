mod server;
mod protocal;
mod db;
mod cursor;
mod comands;

use tokio::{ io::{ AsyncReadExt, AsyncWriteExt }, net::TcpStream };
use anyhow::Result;

#[tokio::main]
async fn main() -> Result<()> {
    tokio::spawn(async {
        if let Err(e) = server::run("127.0.0.1:6379").await {
            eprintln!("server error: {:?}", e);
        }
    });

    // Give the server a moment
    tokio::time::sleep(std::time::Duration::from_millis(100)).await;

    // PING
    let pong = ping().await?;
    println!("PING -> {:?}", String::from_utf8_lossy(&pong));

    // SET
    let ok = set("foo", "bar").await?;
    println!("SET -> {:?}", String::from_utf8_lossy(&ok));

    // GET
    let val = get("foo").await?;
    println!("GET -> {:?}", String::from_utf8_lossy(&val));

    Ok(())
}

async fn send(cmd: u8, payload: &[u8]) -> Result<Vec<u8>> {
    let mut buf = Vec::new();

    let len = (payload.len() + 1) as u32;
    println!("len: {}", len);

    buf.extend_from_slice(&len.to_le_bytes()); // LE length
    buf.push(cmd);
    buf.extend_from_slice(payload);

    let mut stream = TcpStream::connect("127.0.0.1:6379").await?;
    stream.write_all(&buf).await?;

    let mut resp = [0u8; 1024];
    let n = stream.read(&mut resp).await?;

    Ok(resp[..n].to_vec())
}

async fn set(key: &str, value: &str) -> Result<Vec<u8>> {
    let key_bytes = key.as_bytes();
    let value_bytes = value.as_bytes();

    let mut payload = Vec::with_capacity(2 + key_bytes.len() + value_bytes.len());
    payload.extend_from_slice(&(key_bytes.len() as u16).to_le_bytes()); // LE key_len
    payload.extend_from_slice(key_bytes);
    payload.extend_from_slice(value_bytes);

    send(0x02, &payload).await
}

async fn get(key: &str) -> Result<Vec<u8>> {
    send(0x03, key.as_bytes()).await
}

async fn ping() -> Result<Vec<u8>> {
    send(0x01, &[]).await
}
