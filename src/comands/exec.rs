use crate::comands::codec::{ zst_decode, zst_encode };
use crate::cursor::Cursor;
use crate::protocal::codec::encode;
use crate::protocal::frame::Frame;
use crate::db::DB;
use tokio::time::Duration;

pub async fn execute(frame: Frame<'_>) -> Vec<u8> {
    match frame.cmd {
        // 0x01 -> PING
        0x01 => encode(0x01, 0x01, b"PONG"),

        // 0x02 -> SET
        0x02 => {
            let payload = frame.payload;

            // Need at least db_len(2)+ db_name(1) + key_len(2) + key_name(1) + key_val(1)
            if payload.len() < 7 {
                return encode(frame.version, 0xff, b"ERR invalid SET payload");
            }
            let mut cursor = Cursor::new(payload);

            let db_len = match cursor.u16() {
                Some(v) => v as usize,
                None => {
                    return encode(
                        frame.version,
                        0xff,

                        b"ERR invalid SET payload DB length"
                    );
                }
            };

            let db_name = match cursor.bytes(db_len) {
                Some(v) => v.to_vec(),
                None => {
                    return encode(
                        frame.version,
                        0xff,

                        b"ERR invalid SET payload DB_NAME"
                    );
                }
            };

            let key_len = match cursor.u16() {
                Some(v) => v as usize,
                None => {
                    return encode(
                        frame.version,
                        0xff,

                        b"ERR invalid SET payload KEY length"
                    );
                }
            };

            let key_name = match cursor.bytes(key_len) {
                Some(v) => v.to_vec(),
                None => {
                    return encode(
                        frame.version,
                        0xff,

                        b"ERR invalid SET payload KEY_NAME"
                    );
                }
            };

            let mut key_value = match
                cursor.bytes((frame.payload_len as usize) - cursor.consumed())
            {
                Some(v) => v.to_vec(),
                None => {
                    return encode(
                        frame.version,
                        0xff,

                        b"ERR invalid SET payload KEY_VALUE"
                    );
                }
            };

            if frame.flag == 0x01 || frame.flag == 0x03 {
                key_value = match zst_encode(key_value) {
                    Some(v) => v,
                    None => {
                        return encode(
                            frame.version,
                            0xff,

                            b"ERR invalid SET payload KEY_VALUE Compress"
                        );
                    }
                };
            }

            if let Some(ttl) = frame.ttl {
                DB.write().await.set_with_ttl(
                    db_name,
                    key_name,
                    key_value,
                    Duration::from_secs(ttl as u64)
                ).await;
            } else {
                DB.write().await.set(db_name, key_name, key_value).await;
            }

            encode(frame.version, frame.flag, b"OK")
        }

        // 0x03 -> GET
        0x03 => {
            let payload = frame.payload;
            // Need at least db_len(2)+ db_name(1) + key_len(2) + key_name(1) + key_val(1)
            if payload.len() < 7 {
                return encode(frame.version, 0xff, b"ERR invalid SET payload");
            }
            let mut cursor = Cursor::new(payload);

            let db_len = match cursor.u16() {
                Some(v) => v as usize,
                None => {
                    return encode(
                        frame.version,
                        0xff,

                        b"ERR invalid SET payload DB length"
                    );
                }
            };

            let db_name = match cursor.bytes(db_len) {
                Some(v) => v.to_vec(),
                None => {
                    return encode(
                        frame.version,
                        0xff,

                        b"ERR invalid SET payload DB_NAME"
                    );
                }
            };

            let key_len = match cursor.u16() {
                Some(v) => v as usize,
                None => {
                    return encode(
                        frame.version,
                        0xff,

                        b"ERR invalid SET payload KEY length"
                    );
                }
            };

            let key_name = match cursor.bytes(key_len) {
                Some(v) => v.to_vec(),
                None => {
                    return encode(
                        frame.version,
                        0xff,

                        b"ERR invalid SET payload KEY_NAME"
                    );
                }
            };

            let stored = match DB.read().await.get(db_name, key_name).await {
                Some(val) => val.clone(),
                None => {
                    return encode(frame.version, 0xff, b"Key Not Found");
                }
            };
            let value = if frame.flag == 0x01 || frame.flag == 0x03 {
                match zst_decode(&stored) {
                    Some(v) => v,
                    None => {
                        return encode(frame.version, 0xff, b"ERR zstd decode failed");
                    }
                }
            } else {
                stored.to_vec()
            };

            encode(frame.version, frame.flag, &value)
        }
        // 0x04 -> Delete
        0x04 => {
            let payload = frame.payload;
            // Need at least db_len(2)+ db_name(1) + key_len(2) + key_name(1) + key_val(1)
            if payload.len() < 7 {
                return encode(frame.version, 0xff, b"ERR invalid SET payload");
            }
            let mut cursor = Cursor::new(payload);

            let db_len = match cursor.u16() {
                Some(v) => v as usize,
                None => {
                    return encode(
                        frame.version,
                        0xff,

                        b"ERR invalid SET payload DB length"
                    );
                }
            };

            let db_name = match cursor.bytes(db_len) {
                Some(v) => v.to_vec(),
                None => {
                    return encode(
                        frame.version,
                        0xff,

                        b"ERR invalid SET payload DB_NAME"
                    );
                }
            };

            let key_len = match cursor.u16() {
                Some(v) => v as usize,
                None => {
                    return encode(
                        frame.version,
                        0xff,

                        b"ERR invalid SET payload KEY length"
                    );
                }
            };

            let key_name = match cursor.bytes(key_len) {
                Some(v) => v.to_vec(),
                None => {
                    return encode(
                        frame.version,
                        0xff,

                        b"ERR invalid SET payload KEY_NAME"
                    );
                }
            };

            DB.write().await.delete(db_name, key_name).await;

            encode(frame.version, frame.flag, b"OK")
        }

        _ => encode(frame.version, 0xff, b"ERR unknown command"),
    }
}
