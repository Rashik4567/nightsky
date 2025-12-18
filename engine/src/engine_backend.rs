mod structures;

use structures::*;




fn convert_to_dynamic_rigid_body(body: RigidBody, momentum: f64) -> DynamicRigidBody {
    DynamicRigidBody::new(body, momentum)
}


pub fn main() {
//     Input variables from the interface, values only assigned for
//     backend testing purposes. These will all be converted as
//     engine interface inputs in the future.
    let rigid_body_1 = RigidBody::new(1.0, DEFAULT_POSITION, DEFAULT_RIGIDITY);
    let rigid_body_2 = RigidBody::new(1.0, DEFAULT_POSITION, DEFAULT_RIGIDITY);


//     Functions to implement for point masses
    let point_mass_1 = convert_to_dynamic_rigid_body(rigid_body_1, 1.0);
    let point_mass_2 = convert_to_dynamic_rigid_body(rigid_body_2, 1.0);

    println!("{}", (point_mass_2.get_position()))
}