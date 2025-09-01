use bevy_ecs::prelude::*;
use bevy_ecs::system::RunSystemOnce;
use godot::classes::physics_server_3d::BodyState;
use godot::classes::{Mesh, Node3D, PhysicsServer3D, RenderingServer};
use godot::global::randf_range;
use godot::prelude::*;

use crate::bevy_singleton;
use crate::iscene_singleton::ISceneSingleton;

#[derive(GodotClass)]
#[class(base=Node3D)]
struct EcsSpawner {
    // elapsed_time: f64,
    #[var]
    ball_count: i64,
    mesh: Gd<Mesh>,
    base: Base<Node3D>,
}

#[godot_api]
impl INode3D for EcsSpawner {
    fn init(base: Base<Node3D>) -> Self {
        godot_print!("EcsSpawner initialized");

        let mesh = load::<Mesh>("res://sphere.obj");

        Self {
            mesh,
            base,
            ball_count: 1,
        }
    }

    fn ready(&mut self) {
        let mut bp = bevy_singleton::BevySingleton::singleton();
        let scenario = self.base().get_world_3d().unwrap().get_scenario();
        let space = self.base().get_world_3d().unwrap().get_space();
        let mut ps = PhysicsServer3D::singleton();
        let shape = ps.sphere_shape_create();
        ps.shape_set_data(shape, &Variant::from(0.1f32));

        // Add resources
        bp.bind_mut().world.insert_resource(BevyResources {
            scenario,
            base: self.mesh.get_rid(),
            shape,
            // TODO: Replace with this node's space
            space,
        });

        // Add systems
        let _ = bp.bind_mut().world.run_system_once(start_up_bevy);
        let _ = bp.bind_mut().world.run_system_once(list_entities);
        let _ = bp.bind_mut().schedule.add_systems(render_ball);
        bp.bind_mut()
            .physics_schedule
            .add_systems((set_ball_transform, add_ball));
    }

    fn process(&mut self, _delta: f64) {
        self.ball_count += 1;
        // self.elapsed_time += delta;
        // if self.elapsed_time >= 0.025 {
        //     self.spawn_entity();
        //     self.elapsed_time = 0.0;
        // }
        // self.spawn_entity();
    }
}

#[derive(Component)]
struct RenderRID {
    id: Rid,
}

#[derive(Component)]
struct T3D {
    transform: Transform3D,
}

#[derive(Component)]
struct PhysicsRID {
    id: Rid,
}

// Resources

#[derive(Resource)]
struct BevyResources {
    scenario: Rid,
    base: Rid,
    shape: Rid,
    space: Rid,
}

// Tags

#[derive(Component)]
struct Ball;

// Bundles

#[derive(Bundle)]
struct BallBundle {
    ball: Ball,
    transform: T3D,
    render_rid: RenderRID,
    physics_rid: PhysicsRID,
}

fn start_up_bevy(mut commands: Commands, bevy_res: Res<BevyResources>) {
    let mut rs = RenderingServer::singleton();
    let mut b = Vec::<BallBundle>::new();
    let mut ps = PhysicsServer3D::singleton();
    for _ in 0..10 {
        let body = ps.body_create();
        let instance = rs.instance_create();

        let quaternion = Quaternion::new(
            randf_range(-1.0, 1.0) as f32,
            randf_range(-1.0, 1.0) as f32,
            randf_range(-1.0, 1.0) as f32,
            randf_range(-1.0, 1.0) as f32,
        )
        .normalized();
        // Generar una posición aleatoria
        let position = Vector3::new(
            randf_range(-1.0, 1.0) as f32,
            randf_range(1.0, 2.0) as f32,
            randf_range(-1.0, 1.0) as f32,
        );
        let t = Transform3D::new(Basis::from_quaternion(quaternion), position);
        // RenderServer
        rs.instance_set_scenario(instance, bevy_res.scenario);
        rs.instance_set_base(instance, bevy_res.base);
        rs.instance_set_transform(instance, t);
        // rs.instance_set_visible(instance, true);
        // PhysicsServer
        ps.body_set_space(body, bevy_res.space);
        // ps.body_set_mode(body, BodyMode::RIGID);
        ps.body_add_shape(body, bevy_res.shape);
        ps.body_set_shape_transform(
            body,
            0,
            Transform3D {
                basis: Basis::IDENTITY,
                origin: Vector3::ZERO,
            },
        );
        ps.body_set_state(body, BodyState::TRANSFORM, &Variant::from(t));
        b.push(BallBundle {
            ball: Ball,
            transform: T3D { transform: t },
            render_rid: RenderRID { id: instance },
            physics_rid: PhysicsRID { id: body },
        });
        // ps.body_set_force_integration_callback(
        //     body,
        //     &Callable::from_local_fn("PSCallback", |_| Ok(Variant::nil())),
        // );
    }
    commands.spawn_batch(b);
}

fn list_entities(query: Query<(&Ball, &RenderRID)>) {
    for (_ball, rid) in query.iter() {
        godot_print!("Ball with RID: {:?}", rid.id);
    }
}

fn set_ball_transform(mut query: Query<(&Ball, &PhysicsRID, &mut T3D)>) {
    for (_ball, physics_rid, mut t) in query.iter_mut() {
        let ps = PhysicsServer3D::singleton();
        t.transform = ps
            .body_get_state(physics_rid.id, BodyState::TRANSFORM)
            .try_to::<Transform3D>()
            .unwrap_or_else(|_| Transform3D::IDENTITY);
        // transform.transform = ps.body_get_shape_transform(physics_rid.id, 0);
        // transform.transform = Transform3D {
        //     basis: Basis::IDENTITY,
        //     origin: Vector3::new(randf() as f32, randf() as f32, randf() as f32),
        // };
        // godot_print!("{:?}", ps.body_get_shape_count(physics_rid.id));
    }
}

fn render_ball(query: Query<(&Ball, &T3D, &RenderRID)>) {
    // godot_print!("Rendering Balls: {}", query.iter().count());
    for (_ball, t, render_rid) in query.iter() {
        // godot_print!("Rendering Ball at: {:?}", t.transform);
        let mut rs = RenderingServer::singleton();
        rs.instance_set_transform(render_rid.id, t.transform);
    }
}

fn add_ball(mut commands: Commands, bevy_res: Res<BevyResources>) {
    let mut rs = RenderingServer::singleton();
    let mut b = Vec::<BallBundle>::new();
    let mut ps = PhysicsServer3D::singleton();
    for _ in 0..1 {
        let body = ps.body_create();
        let instance = rs.instance_create();

        let quaternion = Quaternion::new(
            randf_range(-1.0, 1.0) as f32,
            randf_range(-1.0, 1.0) as f32,
            randf_range(-1.0, 1.0) as f32,
            randf_range(-1.0, 1.0) as f32,
        )
        .normalized();
        // Generar una posición aleatoria
        let position = Vector3::new(
            randf_range(-1.0, 1.0) as f32,
            randf_range(1.0, 2.0) as f32,
            randf_range(-1.0, 1.0) as f32,
        );
        let t = Transform3D::new(Basis::from_quaternion(quaternion), position);
        // RenderServer
        rs.instance_set_scenario(instance, bevy_res.scenario);
        rs.instance_set_base(instance, bevy_res.base);
        rs.instance_set_transform(instance, t);
        // rs.instance_set_visible(instance, true);
        // PhysicsServer
        ps.body_set_space(body, bevy_res.space);
        // ps.body_set_mode(body, BodyMode::RIGID);
        ps.body_add_shape(body, bevy_res.shape);
        ps.body_set_shape_transform(
            body,
            0,
            Transform3D {
                basis: Basis::IDENTITY,
                origin: Vector3::ZERO,
            },
        );
        ps.body_set_state(body, BodyState::TRANSFORM, &Variant::from(t));
        b.push(BallBundle {
            ball: Ball,
            transform: T3D { transform: t },
            render_rid: RenderRID { id: instance },
            physics_rid: PhysicsRID { id: body },
        });
        // ps.body_set_force_integration_callback(
        //     body,
        //     &Callable::from_local_fn("PSCallback", |_| Ok(Variant::nil())),
        // );
    }
    commands.spawn_batch(b);
}
