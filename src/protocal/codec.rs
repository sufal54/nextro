use crate::{ cursor::Cursor, protocal::frame::Frame };
use anyhow::Result;

#[derive(Debug)]
pub enum DecodeError {
    Incomplete,
    FrameTooLarge,
    Invalid,
}

const MAX_FRAME: usize = 16 * 1024 * 1024;

pub fn decode<'a>(buf: &'a [u8]) -> Result<(Frame<'a>, usize), DecodeError> {
    if buf.len() < 7 {
        return Err(DecodeError::Incomplete); // incomplete
    }

    let mut c = Cursor::new(buf);

    let version = c.u8().ok_or(DecodeError::Invalid)?;
    let flag = c.u8().ok_or(DecodeError::Invalid)?;

    let cmd = c.u8().ok_or(DecodeError::Invalid)?;

    let payload_len = c.u32().ok_or(DecodeError::Invalid)?;
    let len = payload_len as usize;
    if len == 0 {
        return Err(DecodeError::Invalid);
    }

    if (len as usize) > MAX_FRAME {
        return Err(DecodeError::FrameTooLarge);
    }

    if buf.len() < 7 + len {
        return Err(DecodeError::Incomplete); // incomplete
    }

    let payload = c.bytes(len).ok_or(DecodeError::Invalid)?;

    let mut ttl = None;

    if flag == 0x03 || flag == 0x04 {
        if buf.len() < 11 + len {
            return Err(DecodeError::Incomplete); // incomplete
        }

        ttl = c.u32();
    }

    Ok((Frame { version, flag, cmd, payload_len, payload, ttl }, 7 + len))
}

pub fn encode(version: u8, flags: u8, payload: &[u8]) -> Vec<u8> {
    let payload_len = payload.len() as u32;

    let mut out = Vec::with_capacity(1 + 1 + 1 + 4 + payload.len());

    // header
    out.push(version);
    out.push(flags);
    out.extend_from_slice(&payload_len.to_le_bytes());

    // payload
    out.extend_from_slice(payload);

    out
}
