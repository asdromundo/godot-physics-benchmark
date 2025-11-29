use bevy_ecs::prelude::*;
use bevy_ecs::system::RunSystemOnce;
use godot::classes::multi_mesh::TransformFormat;
use godot::classes::physics_server_3d::{BodyParameter, BodyState};
use godot::classes::{
    Mesh, MultiMesh, MultiMeshInstance3D, Node3D, PhysicsServer3D, RenderingServer,
};
use godot::global::randf_range;
use godot::prelude::*;

use crate::bevy_singleton;
use crate::iscene_singleton::ISceneSingleton;

const RS_RENDERING: bool = true;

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
        // PhysicsServer
        let mut ps = PhysicsServer3D::singleton();
        let shape = ps.sphere_shape_create();
        ps.shape_set_data(shape, &Variant::from(0.1f32));
        let space = self.base().get_world_3d().unwrap().get_space();
        // Add resources
        bp.bind_mut().world.insert_resource(PSData { shape, space });

        // RS_RENDERING
        if RS_RENDERING {
            let scenario = self.base().get_world_3d().unwrap().get_scenario();
            bp.bind_mut().world.insert_resource(RSData {
                base: self.mesh.get_rid(),
                scenario,
            });
        } else {
            // Multimesh
            let mut mm3d = MultiMeshInstance3D::new_alloc();
            let mut mm = MultiMesh::new_gd();
            mm.set_mesh(&self.mesh);
            mm.set_transform_format(TransformFormat::TRANSFORM_3D);
            mm.set_instance_count(10000i32);
            mm.set_visible_instance_count(0i32);
            mm3d.set_multimesh(&mm);
            let instance_id = mm3d.instance_id();
            let _ = &self.base_mut().add_child(&mm3d.upcast::<Node>());

            bp.bind_mut()
                .world
                .insert_resource(MultiMeshData { instance_id });
        }

        // Add systems
        bp.bind_mut()
            .physics_schedule
            .add_systems(set_ball_transform);
        if RS_RENDERING {
            bp.bind_mut()
                .schedule
                .add_systems(update_render_ball_transform);
            bp.bind_mut().physics_schedule.add_systems(add_ball_rs);
        } else {
            bp.bind_mut()
                .schedule
                .add_systems(update_multimesh_ball_transform);
            bp.bind_mut().physics_schedule.add_systems(add_ball_mm);
        }
    }

    fn exit_tree(&mut self) {
        let mut bp = bevy_singleton::BevySingleton::singleton();
        let _ = bp.bind_mut().world.run_system_once(unload);
        let _ = bp.bind_mut().world.remove_resource::<PSData>();
        let _ = bp.bind_mut().world.remove_resource::<MultiMeshData>();
        let _ = bp.bind_mut().world.remove_resource::<RSData>();
    }

    fn physics_process(&mut self, _delta: f64) {
        self.ball_count += 1;
        // godot_print!(
        //     "Fps: {}, Ball count: {}",
        //     Engine::singleton().get_frames_per_second(),
        //     self.ball_count
        // );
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
struct PSData {
    space: Rid,
    shape: Rid,
}

#[derive(Resource)]
struct MultiMeshData {
    instance_id: InstanceId,
}

#[derive(Resource)]
struct RSData {
    base: Rid,
    scenario: Rid,
}

// Tags

#[derive(Component)]
struct Ball;

// Bundles

#[derive(Bundle)]
struct BallBundle {
    ball: Ball,
    transform: T3D,
    physics_rid: PhysicsRID,
    // render_rid: RenderRID,
    // multimesh_idx: MMIdx,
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

fn add_ball_rs(mut commands: Commands, ps_data: Res<PSData>, rs_data: Res<RSData>) {
    let mut b = Vec::new();
    let mut rs: Gd<RenderingServer> = RenderingServer::singleton();
    let mut ps = PhysicsServer3D::singleton();

    for _ in 0..1 {
        let body = ps.body_create();
        let _ = ps.body_set_param(body, BodyParameter::BOUNCE, &Variant::from(0.9));
        let _ = ps.body_set_param(body, BodyParameter::FRICTION, &Variant::from(0.1));

        let t = get_random_transform();
        // RenderServer
        let instance = rs.instance_create();
        rs.instance_set_scenario(instance, rs_data.scenario);
        rs.instance_set_base(instance, rs_data.base);
        rs.instance_set_transform(instance, t);
        rs.instance_set_visible(instance, true);

        // PhysicsServer
        ps.body_set_space(body, ps_data.space);
        ps.body_add_shape(body, ps_data.shape);
        ps.body_set_shape_transform(
            body,
            0,
            Transform3D {
                basis: Basis::IDENTITY,
                origin: Vector3::ZERO,
            },
        );
        ps.body_set_state(body, BodyState::TRANSFORM, &Variant::from(t));
        b.push((
            BallBundle {
                ball: Ball,
                transform: T3D { transform: t },
                physics_rid: PhysicsRID { id: body },
            },
            RenderRID { id: instance },
        ));
    }
    commands.spawn_batch(b);
}

fn add_ball_mm(mut commands: Commands, ps_data: Res<PSData>, mm_data: Res<MultiMeshData>) {
    let mut b: Vec<(BallBundle, MMIdx)> = Vec::new();
    let mut ps = PhysicsServer3D::singleton();
    for _ in 0..1 {
        let body = ps.body_create();
        let _ = ps.body_set_param(body, BodyParameter::BOUNCE, &Variant::from(0.9));
        let _ = ps.body_set_param(body, BodyParameter::FRICTION, &Variant::from(0.1));

        let t = get_random_transform();
        // Multimesh
        let mm3d: Gd<MultiMeshInstance3D> = Gd::from_instance_id(mm_data.instance_id);
        let mut mm = mm3d.get_multimesh().unwrap();
        let visible_count = mm.get_visible_instance_count();
        mm.set_visible_instance_count(visible_count + 1);
        mm.set_instance_transform(visible_count, t);
        // PhysicsServer
        ps.body_set_space(body, ps_data.space);
        ps.body_add_shape(body, ps_data.shape);
        ps.body_set_shape_transform(
            body,
            0,
            Transform3D {
                basis: Basis::IDENTITY,
                origin: Vector3::ZERO,
            },
        );
        ps.body_set_state(body, BodyState::TRANSFORM, &Variant::from(t));
        b.push((
            BallBundle {
                ball: Ball,
                transform: T3D { transform: t },
                physics_rid: PhysicsRID { id: body },
            },
            MMIdx {
                multimesh_idx: visible_count,
            },
        ));
    }
    commands.spawn_batch(b);
}

fn update_render_ball_transform(query: Query<(&RenderRID, &T3D), With<Ball>>) {
    // godot_print!("Rendering Balls: {}", query.iter().count());
    let mut rs = RenderingServer::singleton();
    for (render_rid, t) in query.iter() {
        // godot_print!("Rendering Ball at: {:?}", t.transform);
        rs.instance_set_transform(render_rid.id, t.transform);
    }
}

fn update_multimesh_ball_transform(
    mm_data: Res<MultiMeshData>,
    query: Query<(&MMIdx, &T3D), With<Ball>>,
) {
    let mm3d: Gd<MultiMeshInstance3D> = Gd::from_instance_id(mm_data.instance_id);
    let mut mm = mm3d.get_multimesh().unwrap();

    for (multimesh_idx, transform) in query.iter() {
        mm.set_instance_transform(multimesh_idx.multimesh_idx, transform.transform);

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
        // let basis: [Vector3; 3] = transform.transform.basis.to_cols();
        // let origin: [f32; 3] = transform.transform.origin.to_array();
        // // let basis = Basis::IDENTITY.to_cols();
        // // let origin = Vector3::ZERO.to_array();
        // let mut result = [0.0; 12]; // Preallocate array of size 12
        // // godot_print!("Basis: {:?}, Origin: {:?}", basis, origin);
        // result[..3].copy_from_slice(&basis[0].to_array());
        // result[3] = origin[0];
        // result[4..7].copy_from_slice(&basis[1].to_array());
        // result[7] = origin[1];
        // result[8..11].copy_from_slice(&basis[2].to_array());
        // result[11] = origin[2];
        // // result[9..12].copy_from_slice(&origin);
        // // godot_print!("Result: {:?}", result);
        // let idx = multimesh_idx.multimesh_idx as usize * 12;
        // for i in 0..12 {
        //     godot_print!("Original data: {:?}", a[idx + i]);
        //     a[idx + i] = result[i];
        // }
    }
    // });

    // let _ = RenderingServer::singleton().multimesh_set_buffer(mm.get_rid(), &a);
}

fn get_random_transform() -> Transform3D {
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
    Transform3D::new(Basis::from_quaternion(quaternion), position)
}

fn unload(
    mut commands: Commands,
    ps_data: Res<PSData>,
    query: Query<(Entity, &PhysicsRID, Option<&RenderRID>), With<Ball>>,
) {
    let mut rs = RenderingServer::singleton();
    let mut ps = PhysicsServer3D::singleton();
    for (entity, physics_rid, render_rid) in query.iter() {
        if let Some(render_rid) = render_rid {
            rs.free_rid(render_rid.id);
        }
        ps.free_rid(physics_rid.id);
        commands.entity(entity).despawn();
    }
    ps.free_rid(ps_data.shape);
}
