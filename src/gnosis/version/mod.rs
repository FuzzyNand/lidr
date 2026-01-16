use crate::gnosis::{prelude::*, scan::types::Cursor};
use semver::Version;


pub use semver::Version as SemVer;


pub fn parse_version(raw: &str) -> Result<SemVer> {
    
    let clean = raw.trim_start_matches(|c| c == 'v' || c == 'V');

    
    if let Ok(v) = Version::parse(clean) {
        return Ok(v);
    }

    
    
    let dots = clean.chars().filter(|&c| c == '.').count();
    let fixed = match dots {
        0 => format!("{}.0.0", clean),
        1 => format!("{}.0", clean),
        _ => clean.to_string(),
    };

    Version::parse(&fixed).into_diagnostic()
}

#[inline]
pub fn scan_version_str<'a>(c: &mut Cursor<'a>) -> Result<&'a str, ()> {
    let start = *c;
    
    if let b'v' | b'V' = c.curr_char() {
        unsafe { c.advance(1); }
    }

    let mut has_digits = false;
    while !c.is_eof() {
        let b = unsafe { c.curr_unchecked() };
        if b.is_ascii_digit() {
            has_digits = true;
            unsafe { c.advance(1); }
        } else if b == b'.' || b == b'-' || b.is_ascii_alphabetic() {
             
             unsafe { c.advance(1); }
        } else {
            break;
        }
    }

    if !has_digits { return Err(()); }
    Ok(c.slice_from(start))
}
