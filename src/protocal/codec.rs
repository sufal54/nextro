use crate::{ cursor::Cursor, protocal::frame::Frame };

#[derive(Debug)]
pub enum DecodeError {
    Incomplete,
    FrameTooLarge,
    Invalid,
}

const MAX_FRAME: usize = 16 * 1024 * 1024;

pub fn decode<'a>(buf: &'a [u8]) -> Result<(Frame<'a>, usize), DecodeError> {
    if buf.len() < 4 {
        return Err(DecodeError::Incomplete); // incomplete
    }

    let mut c = Cursor::new(buf);
    let len = c.u32().ok_or(DecodeError::Invalid)? as usize;

    if len == 0 {
        return Err(DecodeError::Invalid);
    }

    if len > MAX_FRAME {
        return Err(DecodeError::FrameTooLarge);
    }

    if buf.len() < 4 + len {
        return Err(DecodeError::Incomplete); // incomplete
    }

    let cmd = c.u8().ok_or(DecodeError::Invalid)?;
    let payload = c.bytes(len - 1).ok_or(DecodeError::Invalid)?;

    Ok((Frame { cmd, payload }, 4 + len))
}

pub fn encode(cmd: u8, payload: &[u8]) -> Vec<u8> {
    let len = (1 + payload.len()) as u32;

    let mut out = Vec::with_capacity(4 + (len as usize));
    out.extend_from_slice(&len.to_le_bytes());
    out.push(cmd);
    out.extend_from_slice(payload);

    out
}
