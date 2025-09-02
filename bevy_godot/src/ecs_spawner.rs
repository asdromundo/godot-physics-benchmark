use bevy_ecs::prelude::*;
use godot::classes::multi_mesh::TransformFormat;
use godot::classes::physics_server_3d::BodyState;
use godot::classes::{
    Engine, Mesh, MultiMesh, MultiMeshInstance3D, Node3D, PhysicsServer3D, RenderingServer,
};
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

    fn enter_tree(&mut self) {
        let mut bp = bevy_singleton::BevySingleton::singleton();
        let scenario = self.base().get_world_3d().unwrap().get_scenario();
        let space = self.base().get_world_3d().unwrap().get_space();
        let mut ps = PhysicsServer3D::singleton();
        let shape = ps.sphere_shape_create();
        ps.shape_set_data(shape, &Variant::from(0.1f32));
        let mut rs = RenderingServer::singleton();
        let mm_id = rs.multimesh_create();
        let mut mm3d = MultiMeshInstance3D::new_alloc();
        let mut mm = MultiMesh::new_gd();
        mm.set_mesh(&self.mesh);
        mm.set_transform_format(TransformFormat::TRANSFORM_3D);
        mm.set_instance_count(10000i32);
        mm.set_visible_instance_count(0i32);
        mm3d.set_multimesh(&mm);
        let instance_id = mm3d.instance_id();
        let _ = &self.base_mut().add_child(&mm3d.upcast::<Node>());
        // Add resources
        bp.bind_mut().world.insert_resource(BevyResources {
            scenario,
            base: self.mesh.get_rid(),
            shape,
            space,
            multimesh_3d: instance_id,
            a: [0.0; 120000],
        });
        // bp.bind_mut().world.insert_resource(MM3D {
        //     multimesh_3d: mm3d.upcast_mut(),
        // });

        // Add systems
        // let _ = bp.bind_mut().world.run_system_once(start_up_bevy);
        // let _ = bp.bind_mut().world.run_system_once(list_entities);
        // let _ = bp.bind_mut().schedule.add_systems(render_ball);
        let _ = bp.bind_mut().schedule.add_systems(update_multimesh);
        bp.bind_mut()
            .physics_schedule
            .add_systems((set_ball_transform, add_ball));
    }

    fn process(&mut self, _delta: f64) {
        self.ball_count += 1;
        godot_print!(
            "Fps: {}, Ball count: {}",
            Engine::singleton().get_frames_per_second(),
            self.ball_count
        );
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

#[derive(Component)]
struct MMIdx {
    multimesh_idx: i32,
}

// Resources

#[derive(Resource)]
struct BevyResources {
    scenario: Rid,
    base: Rid,
    shape: Rid,
    space: Rid,
    multimesh_3d: InstanceId,
    a: [f32; 120000],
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
    multimesh_idx: MMIdx,
}

fn _start_up_bevy(mut commands: Commands, bevy_res: Res<BevyResources>) {
    let mut rs = RenderingServer::singleton();
    let mut b = Vec::<BallBundle>::new();
    let mut ps = PhysicsServer3D::singleton();
    for idx in 0..10 {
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
            multimesh_idx: MMIdx { multimesh_idx: idx },
        });
        // ps.body_set_force_integration_callback(
        //     body,
        //     &Callable::from_local_fn("PSCallback", |_| Ok(Variant::nil())),
        // );
    }
    commands.spawn_batch(b);
}

fn _list_entities(query: Query<(&Ball, &RenderRID)>) {
    for (_ball, rid) in query.iter() {
        godot_print!("Ball with RID: {:?}", rid.id);
    }
}

fn set_ball_transform(mut query: Query<(&Ball, &PhysicsRID, &mut T3D)>) {
    // for (_ball, physics_rid, mut t) in query.iter_mut() {
    query
        .par_iter_mut()
        .for_each(|(_ball, physics_rid, mut t)| {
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
        })
}

fn _update_render_ball_transform(query: Query<(&Ball, &T3D, &RenderRID)>) {
    // godot_print!("Rendering Balls: {}", query.iter().count());
    let mut rs = RenderingServer::singleton();
    for (_ball, t, render_rid) in query.iter() {
        // godot_print!("Rendering Ball at: {:?}", t.transform);
        rs.instance_set_transform(render_rid.id, t.transform);
    }
}

fn add_ball(mut commands: Commands, bevy_res: Res<BevyResources>) {
    // let mut rs = RenderingServer::singleton();
    let mut b = Vec::<BallBundle>::new();
    let mut ps = PhysicsServer3D::singleton();
    for _ in 0..1 {
        let body = ps.body_create();
        // let instance = rs.instance_create();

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
        // rs.instance_set_scenario(instance, bevy_res.scenario);
        // rs.instance_set_base(instance, bevy_res.base);
        // rs.instance_set_transform(instance, t);
        // rs.instance_set_visible(instance, true);
        // Multimesh
        let mm3d: Gd<MultiMeshInstance3D> = Gd::from_instance_id(bevy_res.multimesh_3d);
        let mut mm = mm3d.get_multimesh().unwrap();
        // let visible_count = 0;
        let visible_count = mm.get_visible_instance_count();
        mm.set_visible_instance_count(visible_count + 1);
        mm.set_instance_transform(visible_count, t);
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
            render_rid: RenderRID { id: body },
            physics_rid: PhysicsRID { id: body },
            multimesh_idx: MMIdx {
                multimesh_idx: visible_count,
            },
        });
        // ps.body_set_force_integration_callback(
        //     body,
        //     &Callable::from_local_fn("PSCallback", |_| Ok(Variant::nil())),
        // );
    }
    commands.spawn_batch(b);
}

fn update_multimesh(mut bevy_res: ResMut<BevyResources>, query: Query<(&Ball, &MMIdx, &T3D)>) {
    // for (_ball, multimesh_idx, transform) in query.iter() {
    let mm3d: Gd<MultiMeshInstance3D> = Gd::from_instance_id(bevy_res.multimesh_3d);
    let mut mm = mm3d.get_multimesh().unwrap();
    let a = &mut bevy_res.a;

    // let mut a = RenderingServer::singleton().multimesh_get_buffer(mm.get_rid());
    // let mut a: [f32; 120000] = [0.0; 120000];
    for (_ball, multimesh_idx, transform) in query.iter() {
        // query
        //     .par_iter()
        //     .for_each(|(_ball, multimesh_idx, transform)| {
        // godot_print!("Current t {:?}", transform.transform);
        // for i in 0..12 {
        //     godot_print!(
        //         "Original data[{}]: {:?}",
        //         i,
        //         a[multimesh_idx.multimesh_idx as usize * 12 + i]
        //     );
        // }
        // mm.set_instance_transform(multimesh_idx.multimesh_idx, transform.transform);
        let basis: [Vector3; 3] = transform.transform.basis.to_cols();
        let origin: [f32; 3] = transform.transform.origin.to_array();
        // // let basis = Basis::IDENTITY.to_cols();
        // // let origin = Vector3::ZERO.to_array();
        let mut result = [0.0; 12]; // Preallocate array of size 12
        // godot_print!("Basis: {:?}, Origin: {:?}", basis, origin);
        result[..3].copy_from_slice(&basis[0].to_array());
        result[3] = origin[0];
        result[4..7].copy_from_slice(&basis[1].to_array());
        result[7] = origin[1];
        result[8..11].copy_from_slice(&basis[2].to_array());
        result[11] = origin[2];
        // result[9..12].copy_from_slice(&origin);
        // godot_print!("Result: {:?}", result);
        let idx = multimesh_idx.multimesh_idx as usize * 12;
        for i in 0..12 {
            godot_print!("Original data: {:?}", a[idx + i]);
            a[idx + i] = result[i];
        }
    }
    // });
    let pa = PackedFloat32Array::from(&a[..]);
    let _ = RenderingServer::singleton().multimesh_set_buffer(mm.get_rid(), &pa);
}
