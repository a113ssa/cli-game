use crate::helper::{print, print_int};
use crate::lander::Lander;

const TOP_LEFT: &str = "\x1B[H";
const ALTITUDE: &str = "Altitude: ";
const FUEL: &str = "Fuel: ";
const VELOCITY: &str = "Velocity: ";
const STAT_DELIMITER: &str = " | ";

pub fn draw_lander(lander: &Lander) {
    print(TOP_LEFT);

    // print altitude stat
    print(ALTITUDE);
    print_int(lander.y);
    print(STAT_DELIMITER);

    // print fuel stat
    print(FUEL);
    print_int(lander.fuel);
    print(STAT_DELIMITER);

    // print velocity stat
    print(VELOCITY);
    print_int(lander.velocity);
    print("       \n")
}


