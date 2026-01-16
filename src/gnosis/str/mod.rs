pub use smol_str::SmolStr;

pub type SmartStr = SmolStr;

pub fn new_str(s: impl AsRef<str>) -> SmartStr {
    SmartStr::new(s)
}


