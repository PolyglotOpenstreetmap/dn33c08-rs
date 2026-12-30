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

Tested on a Pico W (feature `rp2040`). The feature `rp235xa` for a Pico 2 W compiles, but has not been tried on a board.

## License

[MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE), at your option.
