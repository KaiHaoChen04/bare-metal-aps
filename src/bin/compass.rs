#![no_main]
#![no_std]

extern crate panic_halt as _;

use core::fmt::Write;
use cortex_m_rt::entry;
use microbit::{
    hal::{
        uarte::{Baudrate, Parity, Uarte},
        Delay,
    },
    Board,
};

const MAGNETIC_FIELD: i32 = 30000;
const GRAVITY_STRENGTH: i32 = 700;

#[entry]
fn main() -> ! {
    let mut board = Board::take().unwrap();

    //Configure serial ports
    let mut serial = Uarte::new(
        board.UARTE0,
        board.uart.into(),
        Parity::EXCLUDED,
        Baudrate::BAUD115200,
    );

    //Use the system timer as delay provider
    let mut delay = Delay::new(board.SYST);

    writeln!(serial, "Ready").unwrap();

    loop {}
}
