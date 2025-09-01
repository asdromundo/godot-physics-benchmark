use godot::classes::{Node3D, RigidBody3D};
use godot::prelude::*;

#[derive(GodotClass)]
#[class(base=Node3D)]
struct Spawner {
    // elapsed_time: f64,
    instantiable_scene: Gd<PackedScene>,
    base: Base<Node3D>,
}

#[godot_api]
impl INode3D for Spawner {
    fn init(base: Base<Node3D>) -> Self {
        godot_print!("Spawner initialized");

        let scene: Gd<PackedScene> = load::<PackedScene>("ball.tscn");

        Self {
            // elapsed_time: 0.0,
            instantiable_scene: scene,
            base,
        }
    }

    fn process(&mut self, _delta: f64) {
        // self.elapsed_time += delta;
        // if self.elapsed_time >= 0.025 {
        //     self.spawn_entity();
        //     self.elapsed_time = 0.0;
        // }
        self.spawn_entity();
    }
}

impl Spawner {
    fn spawn_entity(&self) {
        let mut instance = self.instantiable_scene.instantiate_as::<RigidBody3D>();

        instance.set_position(Vector3 {
            x: godot::global::randf() as f32,
            y: 4.0f32,
            z: godot::global::randf() as f32,
        });

        self.to_gd().add_child(&instance.upcast::<Node>());
    }
}
