use crate::helper;

struct Lander {
    y: i32,
    fuel: i32,
}

const GRAVITY: i32 = -2;
const THRUST: i32 = 5;

#[derive(PartialEq)]
enum ThrustStatus {
    On,
    Off,
}

impl Lander {
    fn update(&mut self, thrust_status: &ThrustStatus) {
        let mut velocity = GRAVITY;

        if *thrust_status == ThrustStatus::On && self.fuel > 0 {
            velocity += THRUST;
            self.fuel -= 1;
        }

        self.y = helper::normalize_negative(velocity);
    }
}
