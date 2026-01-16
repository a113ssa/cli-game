use std::{thread, time::Duration};

fn main() {
    let sleep_duration: f32 = 0.4;
    let iteration_number: u8 = 12;
    let mut count: u8 = 0;

    clearscreen::clear().unwrap();

    while count < iteration_number {
        show_art(ascii_art::GEAR_LIGHT, sleep_duration);
        show_art(ascii_art::GEAR_DARK, sleep_duration);
        count += 1;
    }
}

fn show_art(ascii_art: &str, duration: f32) {
    println!("{ascii_art}");
    thread::sleep(Duration::from_secs_f32(duration));
    clearscreen::clear().unwrap();
}

mod ascii_art;
