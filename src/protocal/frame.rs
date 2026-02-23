pub struct Frame<'a> {
    pub cmd: u8,
    pub payload: &'a [u8],
}
