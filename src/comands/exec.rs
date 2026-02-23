use crate::protocal::codec::encode;
use crate::protocal::frame::Frame;
use crate::db::STORE;

pub async fn execute<'a>(frame: Frame<'a>) -> Vec<u8> {
    match frame.cmd {
        0x01 => { encode(0x01, b"PONG") }

        0x02 => {
            if frame.payload.len() < 2 {
                return encode(0xff, b"ERR invalid SET payload");
            }

            let key_len = u16::from_le_bytes([frame.payload[0], frame.payload[1]]) as usize;

            if frame.payload.len() < 2 + key_len {
                return encode(0xff, b"ERR invalid SET payload");
            }

            let key = frame.payload[2..2 + key_len].to_vec();
            let value = frame.payload[2 + key_len..].to_vec();

            STORE.set(key, value).await;
            encode(0x02, b"OK")
        }

        0x03 => {
            match STORE.get(&frame.payload).await {
                Some(val) => encode(0x03, &val),
                None => encode(0x03, b""),
            }
        }

        _ => encode(0xff, b"ERR unknown command"),
    }
}
