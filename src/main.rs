#![no_std]
#![no_main]

use::core::panic::PanicInfo;

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    loop{}
}

#[unsafe(no_mangle)]
pub extern "C" fn _start() -> ! {
    let mut lander = lander::Lander::new();
    let mut input = input::Input::new();
    loop {
        let thrust_status = input.thrust_or_space_pressed();

        lander.update(&thrust_status);
    }
}

mod helper;
mod lander;
mod input;
