use zstd::{ self, decode_all, encode_all };

pub fn zst_encode(buf: Vec<u8>) -> Option<Vec<u8>> {
    match encode_all(&buf[..], 15) {
        Ok(v) => Some(v),
        Err(_) => None,
    }
}

pub fn zst_decode(buf: &[u8]) -> Option<Vec<u8>> {
    match decode_all(&*buf) {
        Ok(v) => Some(v),
        Err(_) => None,
    }
}
