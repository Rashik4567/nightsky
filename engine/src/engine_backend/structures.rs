use std::fmt;


#[derive(Debug, Copy, Clone)]
pub(crate) struct PositionCartesian {
    pub(crate) x: f64,
    pub(crate) y: f64,
}

impl fmt::Display for PositionCartesian {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "({:.2}, {:.2})", self.x, self.y)
    }
}

#[derive(Debug, Copy, Clone)]
pub(crate) struct Rigidity {
    pub(crate) shearing_modulus: f64,
}

pub struct RigidBody {
    rest_mass: f64,
    position: PositionCartesian,
    rigidity: Rigidity,
}

impl RigidBody {
    pub(crate) fn new(rest_mass: f64, positon: PositionCartesian, rigidity: Rigidity) -> RigidBody {
        RigidBody {rest_mass, position: positon, rigidity}
    }
}


pub struct DynamicRigidBody {
    body: RigidBody,
    momentum: f64,
}

impl DynamicRigidBody {
    pub(crate) fn new(body: RigidBody, momentum: f64) -> DynamicRigidBody {

        DynamicRigidBody{body, momentum}
    }
    pub fn get_velocity(self) -> f64 {
        return self.momentum/self.body.rest_mass;
    }

    pub fn set_velocity(&mut self, velocity: f64) {
        self.momentum = velocity*self.body.rest_mass;
    }
    pub fn get_position(self) -> PositionCartesian {
        return self.body.position
    }
    pub fn set_position(&mut self, position: PositionCartesian) {
        self.body.position = position;
    }
}


pub static DEFAULT_POSITION: PositionCartesian = PositionCartesian{x: 0.0, y: 0.0 };
pub static  ORIGIN: PositionCartesian = PositionCartesian{x: 0.0, y: 0.0};
pub static DEFAULT_RIGIDITY: Rigidity = Rigidity{shearing_modulus: 10000.0};

