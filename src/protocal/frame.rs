#[derive(Debug)]
pub struct Frame<'a> {
    pub version: u8,
    pub flag: u8,
    pub cmd: u8,
    pub payload_len: u32,
    pub payload: &'a [u8],
    pub ttl: Option<u32>,
}
