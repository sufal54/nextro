use tokio::net::{ TcpListener, TcpStream };
use tokio::io::{ AsyncReadExt, AsyncWriteExt };

use crate::comands::exec::execute;
use crate::protocal::codec::{ DecodeError, decode };

pub async fn run(addr: &str) -> anyhow::Result<()> {
    let listener = TcpListener::bind(addr).await?;
    println!("Nextro listening on {}", addr);

    loop {
        let (socket, _) = listener.accept().await?;
        tokio::spawn(handle(socket));
    }
}
async fn handle(mut socket: TcpStream) -> anyhow::Result<()> {
    let mut buf = Vec::with_capacity(4096);

    loop {
        let n = socket.read_buf(&mut buf).await?;
        if n == 0 {
            break;
        }

        loop {
            match decode(&buf) {
                Ok((frame, consumed)) => {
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
