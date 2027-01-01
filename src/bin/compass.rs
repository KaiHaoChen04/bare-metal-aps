#![no_main]
#![no_std]

extern crate panic_halt as _;

use core::fmt::Write;
use cortex_m_rt::entry;
use embedded_hal::digital::InputPin;
use lsm303agr::{AccelMode, AccelOutputDataRate, Lsm303agr, MagMode, MagOutputDataRate};
use microbit::{
    display::blocking::Display,
    hal::{
        twim::Twim,
        uarte::{Baudrate, Parity, Uarte},
        Delay, Timer,
    },
    pac::twim0::frequency::FREQUENCY_A,
    Board,
};

const MAGNETIC_FIELD: i32 = 30000;
const GRAVITY_STRENGTH: i32 = 700;

#[derive(Copy, Clone, Debug, Eq, PartialEq)]
enum Mode {
    Compass,
    Accelerometer,
}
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

    // Set up the I2C controller and Inertial Measurement Unit
    writeln!(serial, "Setting up IMU...").unwrap();
    let i2c = Twim::new(board.TWIM0, board.i2c_internal.into(), FREQUENCY_A::K100);
    let mut imu = Lsm303agr::new_with_i2c(i2c);
    imu.init().unwrap(); // wakes the sensor
    imu.set_accel_mode_and_odr(&mut delay, AccelMode::Normal, AccelOutputDataRate::Hz50)
        .unwrap();
    let mut imu = imu.into_mag_continous().ok().unwrap(); //variable shadow turns imu into
                                                          //continous state

    // set up display & timer
    let display = Display::new(board.TIMER0);
    let timer = Timer::new(board.display_pins);

    let mut mode = Mode::Compass;
    let mut button_pressed = false;

    writeln!(serial, "Ready").unwrap();
    loop {}
}
