use bevy_ecs::prelude::*;
use godot::classes::Node;
use godot::prelude::*;

#[derive(GodotClass)]
#[class(base=Node)]
struct BevyECS {
    world: World,
    schedule: Schedule,
    physics_schedule: Schedule,
    base: Base<Node>,
}

#[godot_api]
impl INode for BevyECS {
    fn init(base: Base<Node>) -> Self {
        godot_print!("BevyECS initialized");

        Self {
            world: World::new(),
            schedule: Schedule::default(),
            physics_schedule: Schedule::default(),
            base,
        }
    }

    fn ready(&mut self) {
        godot_print!("BevyECS is ready");

        // Register components
        self.world.register_component::<Position>();
        self.world.register_component::<Velocity>();

        // Add a system to the schedule
        self.schedule.add_systems(movement);
        // self.physics_schedule.add_systems(print_position);

        // Create an entity with Position and Velocity components
        let entity = self
            .world
            .spawn((Position { x: 0.0, y: 0.0 }, Velocity { x: 1.0, y: 1.0 }));

        godot_print!("Spawned entity with ID: {:?}", entity.id());
    }

    fn process(&mut self, _delta: f64) {
        self.schedule.run(&mut self.world);
    }

    fn physics_process(&mut self, _delta: f64) {
        self.physics_schedule.run(&mut self.world);
    }
}

#[derive(Component)]
struct Position {
    x: f32,
    y: f32,
}
#[derive(Component)]
struct Velocity {
    x: f32,
    y: f32,
}

// This system moves each entity with a Position and Velocity component
fn movement(mut query: Query<(&mut Position, &Velocity)>) {
    for (mut position, velocity) in &mut query {
        position.x += velocity.x;
        position.y += velocity.y;
    }
}

fn _print_position(query: Query<&Position>) {
    for position in &query {
        godot_print!("Entity Position: ({}, {})", position.x, position.y);
    }
}
