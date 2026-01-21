use crate::helper;

pub struct Lander {
    y: i32,
    fuel: i32,
    velocity: i32,
}

const GRAVITY: i32 = -2;
const THRUST: i32 = 5;

#[derive(PartialEq)]
pub enum ThrustStatus {
    On,
    Off,
}

impl Lander {
    pub fn new() -> Self {
        Self {
            y: 100,
            fuel: 30,
            velocity: 0,
        }
    }

    pub fn update(&mut self, thrust_status: &ThrustStatus) {
        let mut acceleration = GRAVITY;

        if *thrust_status == ThrustStatus::On && self.fuel > 0 {
            acceleration += THRUST;
            self.velocity += acceleration;
            self.fuel -= 1;
        }

        self.velocity += acceleration;
        self.y = helper::normalize_negative(self.velocity);
    }
}
