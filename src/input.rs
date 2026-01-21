use crate::helper;
use crate::lander;

struct Buttons {
    thrust: u8,
    space: u8,
}

impl Buttons {
    pub fn new(thrust: u8) -> Self {
        Self {
            thrust: thrust,
            space: b' ',
        }
    }
}

pub struct Input {
    pressed_key: u8,
    buttons: Buttons,
}

impl Input {
    pub fn new() -> Self {
        Self {
            pressed_key: 0,
            buttons: Buttons::new(b'w'),
        }
    }

    pub fn thrust_or_space_pressed(&mut self) -> lander::ThrustStatus {
        self.check_pressed_button();

        if self.pressed_key == self.buttons.thrust || self.pressed_key == self.buttons.space {
            return lander::ThrustStatus::On;
        }

        return lander::ThrustStatus::Off;
    }

    fn check_pressed_button(&mut self) {
        let mut buf = [0u8; 1];

        let n = helper::syscall_read(helper::STDIN, &mut buf);

        if n > 0 {
            self.pressed_key = buf[0];
        } else {
            self.pressed_key = 0;
        }
    }
}

