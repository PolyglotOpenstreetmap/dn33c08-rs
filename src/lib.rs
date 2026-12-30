//! DN33C08 board: 8 relays, 8 inputs, 4 buttons and a 4-digit 7-segment display.
//!
//! `let board = dn33c08::board!(p);` takes only this board's pins out of the embassy-rp
//! peripherals. The WiFi pins (23, 24, 25, 29) and everything else stay available in `p`.
#![no_std]

mod font;
#[cfg(target_os = "none")]
mod hardware;
#[cfg(target_os = "none")]
pub use hardware::*;
#[cfg(all(target_os = "none", feature = "rs485"))]
pub mod rs485;
