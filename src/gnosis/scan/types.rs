#[derive(Clone, Copy)]
pub struct Cursor<'a> {
    pub ptr: *const u8,
    pub start_ptr: *const u8,
    pub end: *const u8,
    pub _marker: std::marker::PhantomData<&'a u8>,
}

pub const T_WS: u8          = 1 << 0; 
pub const T_ID_START: u8    = 1 << 1; 
pub const T_ID_PART: u8     = 1 << 2; 
pub const T_DIGIT: u8       = 1 << 3; 

pub static CHAR_PROPS: [u8; 256] = {
    let mut table = [0u8; 256];
    let mut i = 0;
    while i < 256 {
        let b = i as u8;
        if b == b' ' || b == b'\t' || b == b'\n' || b == b'\r' { 
            table[i] |= T_WS; 
        }
        if (b >= b'a' && b <= b'z') || (b >= b'A' && b <= b'Z') || b == b'_' {
            table[i] |= T_ID_START | T_ID_PART;
        }
        if b >= b'0' && b <= b'9' {
            table[i] |= T_DIGIT | T_ID_PART;
        }
        i += 1;
    }
    table
};

pub trait ScannerAlgo: Send + Sync + 'static {
    fn name(&self) -> &'static str;

    fn lane_width(&self) -> usize;

    unsafe fn skip_ws(&self, ptr: *const u8, end: *const u8) -> *const u8;

    unsafe fn scan_identifier(&self, ptr: *const u8, end: *const u8) -> *const u8;

    unsafe fn find_byte(&self, ptr: *const u8, end: *const u8, needle: u8) -> *const u8;
}

