use tokio::net::{ TcpListener, TcpStream, UdpSocket };
use tokio::io::{ AsyncReadExt, AsyncWriteExt };

use crate::comands::exec::execute;
use crate::protocal::codec::{ DecodeError, decode };

pub async fn run(addr: &str) -> anyhow::Result<()> {
    let listener = TcpListener::bind(addr).await?;
    let port = listener.local_addr()?.port();

    println!("Nextro listening... ");
    println!("127.0.0.1:{}", port);
    if let Ok(lan_ip) = lan_ip().await {
        println!("{}:{}", lan_ip, port);
    }
    loop {
        let (socket, _) = listener.accept().await?;
        tokio::spawn(handle(socket));
    }
}
async fn lan_ip() -> anyhow::Result<String> {
    let sock = UdpSocket::bind("0.0.0.0:0").await?;
    sock.connect("8.8.8.8:80").await?;
    Ok(sock.local_addr()?.ip().to_string())
}
async fn handle(mut socket: TcpStream) -> anyhow::Result<()> {
    let mut buf = Vec::with_capacity(4096);

    loop {
        let n = socket.read_buf(&mut buf).await?;
        if n == 0 {
            break;
        }

        loop {
            // Parse the into Frame Object
            match decode(&buf) {
                Ok((frame, consumed)) => {
                    // Ececute the Commands and send proper responce

                    let response = execute(frame).await;
                    socket.write_all(&response).await?;
                    buf.drain(..consumed);
                }

                Err(DecodeError::Incomplete) => {
                    // decoder reports incomplete frame  wait for more data
                    break;
                }

                Err(DecodeError::FrameTooLarge) => {
                    eprintln!("Client sent oversized frame");
                    return Ok(()); // close connection
                }

                Err(DecodeError::Invalid) => {
                    eprintln!("Invalid protocol");
                    return Ok(()); // close connection
                }
            }
        }
    }

    Ok(())
}
