//! Segment bits:
//! ```text
//!    0
//!  2   1
//!    7
//!  3   6
//!    4   .5
//! ```
#![cfg_attr(not(target_os = "none"), allow(dead_code))] // used by the hardware module only

const DOT: u8 = 0x20;

/// Text to segments. A '.' lights the dot of the digit before it; unknown characters are blank.
pub fn segments(text: &[u8]) -> [u8; 4] {
    let mut out = [0; 4];
    let mut len = 0;
    for &c in text {
        if c == b'.' && len > 0 {
            out[len - 1] |= DOT;
        } else if len < 4 {
            out[len] = segment(c);
            len += 1;
        } else {
            break;
        }
    }
    out
}

fn segment(c: u8) -> u8 {
    match c {
        b'0' => 0x5F, b'1' => 0x42, b'2' => 0x9B, b'3' => 0xD3, b'4' => 0xC6,
        b'5' => 0xD5, b'6' => 0xDD, b'7' => 0x43, b'8' => 0xDF, b'9' => 0xD7,
        b'A' => 0xCF, b'B' => 0xDC, b'C' => 0x1D, b'D' => 0xDA, b'E' => 0x9D, b'F' => 0x8D,
        b'G' => 0x5D, b'H' => 0xCE, b'I' => 0x0C, b'J' => 0x52, b'K' => 0xEE, b'L' => 0x1C,
        b'M' => 0x6F, b'N' => 0xC6, b'O' => 0xD8, b'P' => 0x8F, b'Q' => 0xF8, b'R' => 0xEF,
        b'S' => 0x1B, b'T' => 0x9C, b'U' => 0x5E, b'V' => 0x5E, b'W' => 0x5E, b'X' => 0xEE,
        b'Y' => 0xD6, b'Z' => 0x1B,
        b'a' => 0xDB, b'b' => 0xDC, b'c' => 0x98, b'd' => 0xDA, b'e' => 0x9F, b'f' => 0x8D,
        b'g' => 0xD7, b'h' => 0xCC, b'i' => 0x40, b'j' => 0x52, b'k' => 0xEE, b'l' => 0x1C,
        b'm' => 0x4F, b'n' => 0xC8, b'o' => 0xD8, b'p' => 0x8F, b'q' => 0xF8, b'r' => 0x88,
        b's' => 0xD5, b't' => 0x9C, b'u' => 0x58, b'v' => 0x58, b'w' => 0x58, b'x' => 0xEE,
        b'y' => 0xD6, b'z' => 0x1B,
        b'-' => 0x80,
        _ => 0,
    }
}

#[test]
fn text_to_segments() {
    assert_eq!(segments(b"1 -"), [0x42, 0, 0x80, 0]);
    assert_eq!(segments(b"192.1"), [0x42, 0xD7, 0x9B | DOT, 0x42]);
    assert_eq!(segments(b"1234."), [0x42, 0x9B, 0xD3, 0xC6 | DOT]);
    assert_eq!(segments(b"12345."), [0x42, 0x9B, 0xD3, 0xC6]);
}
