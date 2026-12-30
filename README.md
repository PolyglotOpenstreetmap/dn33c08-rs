# dn33c08

Rust board support for the eletechsup DN33C08 expansion board (8 relays, 8 inputs, 4 buttons, 4-digit display)
with a Raspberry Pi Pico W, using [Embassy](https://embassy.dev).

```toml
[dependencies]
dn33c08 = { git = "https://github.com/PolyglotOpenstreetmap/dn33c08-rs", features = ["rp2040"] }
```

```rust
let p = embassy_rp::init(Default::default());
let mut board = dn33c08::board!(p); // takes only the board's pins, the WiFi pins stay free

board.display.set(b"1 on");
loop {
    if board.inputs[0].is_low() {
        board.relays[0].set_high();
    }
    board.display.refresh(); // lights one digit, so call it every 3 ms
    embassy_time::Timer::after_millis(3).await;
}
```

| Function | GPIO | Active |
|---|---|---|
| Relays 1-8 | 13, 12, 28, 27, 26, 19, 17, 16 | high |
| Inputs 1-8 | 3, 4, 5, 6, 7, 8, 14, 15 | low, with pull-up |
| Buttons 1-4 | 18, 20, 21, 22 | low, with pull-up |
| Display | latch 9, clock 10, data 11 | |
| RS-485 (SP3485) | TX 0, RX 1, direction 2 | direction high = send |

## RS-485

Enable the feature `rs485`. `send` switches the port to sending and back to receiving after the last byte.
`board!` leaves pins 0, 1 and 2 alone, so both can be used together.

```rust
use embassy_rp::{bind_interrupts, peripherals::UART0, uart};

bind_interrupts!(struct Irqs {
    UART0_IRQ => uart::BufferedInterruptHandler<UART0>;
});

static TX: StaticCell<[u8; 256]> = StaticCell::new();
static RX: StaticCell<[u8; 256]> = StaticCell::new();
let mut port = dn33c08::rs485::Rs485::new(
    p.UART0, p.PIN_0, p.PIN_1, p.PIN_2, Irqs, TX.init([0; 256]), RX.init([0; 256]), 9600,
);
port.send(&[0x01, 0x05, 0x00, 0x00, 0xFF, 0x00, 0x8C, 0x3A]).await?; // Modbus: switch on relay 1 of device 1
let n = port.read(&mut buffer).await?;
```

The board has no termination resistor. At the end of a long cable, put 120 ohm between A and B.

The RS-485 pins come from the manufacturer's schematic. This feature compiles, but has not been tried with a device yet.

## Status

Tested on a Pico W (feature `rp2040`). The feature `rp235xa` for a Pico 2 W compiles, but has not been tried on a board.

## License

[MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE), at your option.
