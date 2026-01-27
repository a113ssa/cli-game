use crate::helper;

pub struct Lander {
    pub y: i32,
    pub fuel: i32,
    pub velocity: i32,
}

const GRAVITY: i32 = -1;
const THRUST: i32 = 3;

#[derive(PartialEq)]
pub enum ThrustStatus {
    On,
    Off,
}

impl Lander {
    pub fn new() -> Self {
        Self {
            y: 30,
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
