use godot::prelude::*;

struct MyExtension;

#[gdextension]
unsafe impl ExtensionLibrary for MyExtension {}

// mod b;
mod bevy_singleton;
mod ecs_spawner;
mod iscene_singleton;
mod singleton_register_plugin;
// mod bevy_plugin;
// mod bevy_world;
// mod spawner;
