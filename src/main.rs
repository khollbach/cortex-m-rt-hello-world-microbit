#![no_std]
#![no_main]

use panic_halt as _;
use cortex_m_rt::entry;

#[entry]
fn main() -> ! {
    // turn all LEDs on

    for (port, pin) in ROWS {
        configure_pin(port, pin, true);
    }

    for (port, pin) in COLS {
        configure_pin(port, pin, false);
    }

    loop {}
}

const ROWS: [(u32, u32); 5] = [
    (0, 21),
    (0, 22),
    (0, 15),
    (0, 24),
    (0, 19),
];

const COLS: [(u32, u32); 5] = [
    (0, 28),
    (0, 11),
    (0, 31),
    (1, 05),
    (0, 30),
];

fn configure_pin(port: u32, pin: u32, initial_state: bool) {
    assert!(port < 2);
    assert!(pin < 32);

    let base = match port {
        0 => 0x5000_0000,
        1 => 0x5000_0300,
        _ => unreachable!(),
    };

    let out_set_clr = match initial_state {
        true => base + 0x508,
        false => base + 0x50c,
    };
    let bit = 1 << pin;
    unsafe { (out_set_clr as *mut u32).write_volatile(bit) };

    let pin_cnf = base + 0x700 + pin * 0x4;
    let cnf = 0x0000_0003; // output
    unsafe { (pin_cnf as *mut u32).write_volatile(cnf) };
}
