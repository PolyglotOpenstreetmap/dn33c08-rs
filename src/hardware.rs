use cortex_m::asm::delay;
use embassy_rp::Peri;
use embassy_rp::gpio::{AnyPin, Input, Level, Output, Pull};

type Pin = Peri<'static, AnyPin>;

/// Filled in by [`board!`](crate::board).
pub struct Pins {
    pub relays: [Pin; 8],
    pub inputs: [Pin; 8],
    pub buttons: [Pin; 4],
    pub latch: Pin,
    pub clock: Pin,
    pub data: Pin,
}

/// Set up the board from the embassy-rp peripherals, moving out only the pins it uses.
#[macro_export]
macro_rules! board {
    ($p:ident) => {
        $crate::Board::new($crate::Pins {
            relays: [
                $p.PIN_13.into(), $p.PIN_12.into(), $p.PIN_28.into(), $p.PIN_27.into(),
                $p.PIN_26.into(), $p.PIN_19.into(), $p.PIN_17.into(), $p.PIN_16.into(),
            ],
            inputs: [
                $p.PIN_3.into(), $p.PIN_4.into(), $p.PIN_5.into(), $p.PIN_6.into(),
                $p.PIN_7.into(), $p.PIN_8.into(), $p.PIN_14.into(), $p.PIN_15.into(),
            ],
            buttons: [$p.PIN_18.into(), $p.PIN_20.into(), $p.PIN_21.into(), $p.PIN_22.into()],
            latch: $p.PIN_9.into(),
            clock: $p.PIN_10.into(),
            data: $p.PIN_11.into(),
        })
    };
}

pub struct Board {
    /// High = relay on. All off at start.
    pub relays: [Output<'static>; 8],
    /// Low = active.
    pub inputs: [Input<'static>; 8],
    /// Low = pressed.
    pub buttons: [Input<'static>; 4],
    pub display: Display,
}

impl Board {
    pub fn new(pins: Pins) -> Self {
        Self {
            relays: pins.relays.map(|pin| Output::new(pin, Level::Low)),
            inputs: pins.inputs.map(|pin| Input::new(pin, Pull::Up)),
            buttons: pins.buttons.map(|pin| Input::new(pin, Pull::Up)),
            display: Display {
                latch: Output::new(pins.latch, Level::High),
                clock: Output::new(pins.clock, Level::High),
                data: Output::new(pins.data, Level::High),
                segments: [0; 4],
                digit: 0,
            },
        }
    }
}

pub struct Display {
    latch: Output<'static>,
    clock: Output<'static>,
    data: Output<'static>,
    segments: [u8; 4],
    digit: usize,
}

impl Display {
    /// Set the text, e.g. `b"1 60"` or `b"192."`. Shown by the following `refresh` calls.
    pub fn set(&mut self, text: &[u8]) {
        self.segments = crate::font::segments(text);
    }

    /// Light the next digit. Call every 3 ms; the digits are lit one at a time.
    pub fn refresh(&mut self) {
        // Digit select (active low), then segments, MSB first.
        let word = u16::from_be_bytes([!(1 << self.digit), self.segments[self.digit]]);
        for bit in (0..16).rev() {
            self.data.set_level((word >> bit & 1 == 1).into());
            pulse(&mut self.clock);
        }
        pulse(&mut self.latch);
        self.digit = (self.digit + 1) % 4;
    }
}

/// Low-high pulse of about 0.5 us per phase; full GPIO speed may be too fast for the shift registers.
fn pulse(pin: &mut Output<'static>) {
    pin.set_low();
    delay(60);
    pin.set_high();
    delay(60);
}
