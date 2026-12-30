//! The board's RS-485 port: an SP3485 on UART0, with the direction on GPIO 2.
use embassy_rp::gpio::{Level, Output};
use embassy_rp::interrupt::typelevel::{Binding, UART0_IRQ};
use embassy_rp::peripherals::{PIN_0, PIN_1, PIN_2, UART0};
use embassy_rp::uart::{BufferedInterruptHandler, BufferedUart, Config, Error};
use embassy_rp::{Peri, pac};
use embassy_time::Timer;
use embedded_io_async::{Read, Write};

pub struct Rs485 {
    uart: BufferedUart,
    direction: Output<'static>,
}

impl Rs485 {
    /// 8 data bits, no parity, 1 stop bit. The port starts receiving.
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        uart: Peri<'static, UART0>,
        tx: Peri<'static, PIN_0>,
        rx: Peri<'static, PIN_1>,
        direction: Peri<'static, PIN_2>,
        irq: impl Binding<UART0_IRQ, BufferedInterruptHandler<UART0>>,
        tx_buffer: &'static mut [u8],
        rx_buffer: &'static mut [u8],
        baudrate: u32,
    ) -> Self {
        let direction = Output::new(direction, Level::Low);
        let mut config = Config::default();
        config.baudrate = baudrate;
        let uart = BufferedUart::new(uart, tx, rx, irq, tx_buffer, rx_buffer, config);
        // The SP3485 lets go of RX while sending; without a pull-up that would be read as data.
        pac::PADS_BANK0.gpio(1).modify(|pad| {
            pad.set_pde(false);
            pad.set_pue(true);
        });
        Self { uart, direction }
    }

    /// Sends all bytes and returns when the last one has left, so the other side can answer.
    pub async fn send(&mut self, data: &[u8]) -> Result<(), Error> {
        let _sending = Sending::start(&mut self.direction);
        self.uart.write_all(data).await?;
        self.uart.flush().await?;
        while self.uart.busy() {
            Timer::after_micros(100).await;
        }
        Ok(())
    }

    /// Waits for data and returns how many bytes were read, which may be only part of a message.
    pub async fn read(&mut self, buffer: &mut [u8]) -> Result<usize, Error> {
        self.uart.read(buffer).await
    }
}

/// Goes back to receiving when dropped, also if `send` is cancelled, so the bus never stays blocked.
struct Sending<'a>(&'a mut Output<'static>);

impl<'a> Sending<'a> {
    fn start(direction: &'a mut Output<'static>) -> Self {
        direction.set_high();
        Self(direction)
    }
}

impl Drop for Sending<'_> {
    fn drop(&mut self) {
        self.0.set_low();
    }
}
