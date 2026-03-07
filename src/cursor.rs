pub struct Cursor<'a> {
    buf: &'a [u8],
    pos: usize,
}
#[allow(dead_code)]
impl<'a> Cursor<'a> {
    pub fn new(buf: &'a [u8]) -> Self {
        Self { buf, pos: 0 }
    }

    pub fn rest_len(&self) -> usize {
        self.buf.len().saturating_sub(self.pos)
    }

    pub fn u8(&mut self) -> Option<u8> {
        if self.pos + 1 > self.buf.len() {
            return None;
        }

        let bytes: [u8; 1] = self.buf[self.pos..self.pos + 1].try_into().ok()?;
        self.pos += 1;

        Some(u8::from_le_bytes(bytes))
    }

    pub fn u16(&mut self) -> Option<u16> {
        if self.pos + 2 > self.buf.len() {
            return None;
        }

        let bytes: [u8; 2] = self.buf[self.pos..self.pos + 2].try_into().ok()?;
        self.pos += 2;

        Some(u16::from_le_bytes(bytes))
    }

    pub fn u32(&mut self) -> Option<u32> {
        if self.pos + 4 > self.buf.len() {
            return None;
        }

        let bytes: [u8; 4] = self.buf[self.pos..self.pos + 4].try_into().ok()?;
        self.pos += 4;

        Some(u32::from_le_bytes(bytes))
    }

    pub fn bytes(&mut self, n: usize) -> Option<&'a [u8]> {
        if self.pos + n > self.buf.len() {
            return None;
        }
        let s = &self.buf[self.pos..self.pos + n];
        self.pos += n;
        Some(s)
    }
    pub fn consumed(&self) -> usize {
        self.pos
    }
}
