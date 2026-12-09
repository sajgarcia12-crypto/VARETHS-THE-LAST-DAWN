use bevy::prelude::*;
use bevy::window::{PresentMode, WindowMode};

const ARENA_HALF_SIZE: f32 = 14.0;
const MOVE_SPEED: f32 = 6.5;
const JOYSTICK_RADIUS: f32 = 62.0;

#[derive(Component)]
struct Player;

#[derive(Component)]
struct PlayerMotion {
    vertical_speed: f32,
    grounded: bool,
    jump_was_down: bool,
}

#[derive(Resource, Default)]
struct MoveInput(Vec2);

#[bevy_main]
fn main() {
    App::new()
        .insert_resource(ClearColor(Color::srgb(0.025, 0.035, 0.06)))
        .insert_resource(AmbientLight {
            color: Color::srgb(0.68, 0.76, 1.0),
            brightness: 260.0,
        })
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "VARETHS - Arena 3D".into(),
                resolution: (960.0, 540.0).into(),
                resizable: false,
                mode: WindowMode::Windowed,
                present_mode: PresentMode::AutoVsync,
                ..default()
            }),
            ..default()
        }))
        .init_resource::<MoveInput>()
        .add_systems(Startup, setup)
        .add_systems(Update, (read_touch_controls, move_player, follow_camera))
        .run();
}

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let floor_material = materials.add(Color::srgb(0.105, 0.13, 0.19));
    let wall_material = materials.add(Color::srgb(0.16, 0.21, 0.30));
    let trim_material = materials.add(Color::srgb(0.25, 0.55, 0.72));
    let player_material = materials.add(Color::srgb(0.78, 0.84, 0.95));

    // Arena floor.
    commands.spawn(PbrBundle {
        mesh: meshes.add(Plane3d::default().mesh().size(ARENA_HALF_SIZE * 2.0, ARENA_HALF_SIZE * 2.0)),
        material: floor_material,
        ..default()
    });

    // Low perimeter walls and luminous corner pillars.
    for (x, z, sx, sz) in [
        (0.0, -ARENA_HALF_SIZE, ARENA_HALF_SIZE * 2.0, 0.45),
        (0.0, ARENA_HALF_SIZE, ARENA_HALF_SIZE * 2.0, 0.45),
        (-ARENA_HALF_SIZE, 0.0, 0.45, ARENA_HALF_SIZE * 2.0),
        (ARENA_HALF_SIZE, 0.0, 0.45, ARENA_HALF_SIZE * 2.0),
    ] {
        commands.spawn(PbrBundle {
            mesh: meshes.add(Cuboid::new(sx, 1.4, sz)),
            material: wall_material.clone(),
            transform: Transform::from_xyz(x, 0.7, z),
            ..default()
        });
    }

    for x in [-10.5, 10.5] {
        for z in [-10.5, 10.5] {
            commands.spawn(PbrBundle {
                mesh: meshes.add(Cuboid::new(0.55, 3.2, 0.55)),
                material: trim_material.clone(),
                transform: Transform::from_xyz(x, 1.6, z),
                ..default()
            });
        }
    }

    // Simple central markings to make movement and distance easy to judge.
    for x in [-6.0, 0.0, 6.0] {
        commands.spawn(PbrBundle {
            mesh: meshes.add(Cuboid::new(0.06, 0.025, 18.0)),
            material: trim_material.clone(),
            transform: Transform::from_xyz(x, 0.025, 0.0),
            ..default()
        });
    }
    for z in [-6.0, 0.0, 6.0] {
        commands.spawn(PbrBundle {
            mesh: meshes.add(Cuboid::new(18.0, 0.025, 0.06)),
            material: trim_material.clone(),
            transform: Transform::from_xyz(0.0, 0.026, z),
            ..default()
        });
    }

    // Temporary player model. It will be replaced by the first anime character model later.
    commands.spawn((
        PbrBundle {
            mesh: meshes.add(Capsule3d::new(0.42, 1.05)),
            material: player_material,
            transform: Transform::from_xyz(0.0, 1.0, 0.0),
            ..default()
        },
        Player,
        PlayerMotion {
            vertical_speed: 0.0,
            grounded: true,
            jump_was_down: false,
        },
    ));

    commands.spawn(DirectionalLightBundle {
        directional_light: DirectionalLight {
            illuminance: 8500.0,
            shadows_enabled: false,
            ..default()
        },
        transform: Transform::from_xyz(-5.0, 10.0, 6.0)
            .looking_at(Vec3::ZERO, Vec3::Y),
        ..default()
    });

    commands.spawn(Camera3dBundle {
        transform: Transform::from_xyz(0.0, 7.0, 10.5)
            .looking_at(Vec3::new(0.0, 1.0, 0.0), Vec3::Y),
        ..default()
    });

    // Touch controls: translucent joystick on the left and jump button on the right.
    commands.spawn(NodeBundle {
        style: Style {
            position_type: PositionType::Absolute,
            left: Val::Px(28.0),
            bottom: Val::Px(28.0),
            width: Val::Px(132.0),
            height: Val::Px(132.0),
            border: UiRect::all(Val::Px(3.0)),
            border_radius: BorderRadius::all(Val::Percent(50.0)),
            ..default()
        },
        background_color: BackgroundColor(Color::srgba(0.35, 0.48, 0.68, 0.24)),
        ..default()
    }).with_children(|parent| {
        parent.spawn(NodeBundle {
            style: Style {
                position_type: PositionType::Absolute,
                left: Val::Px(42.0),
                top: Val::Px(42.0),
                width: Val::Px(42.0),
                height: Val::Px(42.0),
                border_radius: BorderRadius::all(Val::Percent(50.0)),
                ..default()
            },
            background_color: BackgroundColor(Color::srgba(0.78, 0.86, 1.0, 0.65)),
            ..default()
        });
    });

    commands.spawn(NodeBundle {
        style: Style {
            position_type: PositionType::Absolute,
            right: Val::Px(42.0),
            bottom: Val::Px(42.0),
            width: Val::Px(94.0),
            height: Val::Px(94.0),
            border: UiRect::all(Val::Px(3.0)),
            border_radius: BorderRadius::all(Val::Percent(50.0)),
            ..default()
        },
        background_color: BackgroundColor(Color::srgba(0.55, 0.24, 0.34, 0.58)),
        ..default()
    });
}

fn read_touch_controls(
    touches: Res<Touches>,
    keys: Res<ButtonInput<KeyCode>>,
    windows: Query<&Window, With<PrimaryWindow>>,
    mut movement: ResMut<MoveInput>,
    mut player_query: Query<&mut PlayerMotion, With<Player>>,
    time: Res<Time>,
) {
    let Ok(window) = windows.get_single() else { return; };
    let size = Vec2::new(window.width(), window.height());
    let joystick_center = Vec2::new(94.0, size.y - 94.0);
    let jump_center = Vec2::new(size.x - 89.0, size.y - 89.0);

    let mut direction = Vec2::ZERO;
    if keys.pressed(KeyCode::KeyA) || keys.pressed(KeyCode::ArrowLeft) { direction.x -= 1.0; }
    if keys.pressed(KeyCode::KeyD) || keys.pressed(KeyCode::ArrowRight) { direction.x += 1.0; }
    if keys.pressed(KeyCode::KeyW) || keys.pressed(KeyCode::ArrowUp) { direction.y += 1.0; }
    if keys.pressed(KeyCode::KeyS) || keys.pressed(KeyCode::ArrowDown) { direction.y -= 1.0; }

    let mut jump_down = keys.pressed(KeyCode::Space);
    for touch in touches.iter() {
        let position = touch.position();
        if position.x < size.x * 0.48 && position.distance(joystick_center) < JOYSTICK_RADIUS * 1.8 {
            let offset = (position - joystick_center) / JOYSTICK_RADIUS;
            direction = Vec2::new(offset.x, -offset.y).clamp_length_max(1.0);
        }
        if position.distance(jump_center) < 72.0 {
            jump_down = true;
        }
    }

    movement.0 = direction.clamp_length_max(1.0);

    if let Ok(mut motion) = player_query.get_single_mut() {
        let jump_pressed = jump_down && !motion.jump_was_down;
        motion.jump_was_down = jump_down;
        if jump_pressed && motion.grounded {
            motion.vertical_speed = 7.0;
            motion.grounded = false;
        }
    }

    let _ = time.delta_seconds();
}

fn move_player(
    time: Res<Time>,
    movement: Res<MoveInput>,
    mut player_query: Query<(&mut Transform, &mut PlayerMotion), With<Player>>,
) {
    let Ok((mut transform, mut motion)) = player_query.get_single_mut() else { return; };
    let delta = time.delta_seconds().min(1.0 / 30.0);

    let direction = Vec3::new(movement.0.x, 0.0, movement.0.y);
    if direction.length_squared() > 0.001 {
        transform.translation += direction.normalize() * MOVE_SPEED * delta;
        transform.rotation = Quat::from_rotation_y(direction.x.atan2(direction.z));
    }

    // Lightweight jump arc; the arena floor is at y = 0.
    motion.vertical_speed -= 19.0 * delta;
    transform.translation.y += motion.vertical_speed * delta;
    if transform.translation.y <= 1.0 {
        transform.translation.y = 1.0;
        motion.vertical_speed = 0.0;
        motion.grounded = true;
    }

    transform.translation.x = transform.translation.x.clamp(-ARENA_HALF_SIZE + 1.0, ARENA_HALF_SIZE - 1.0);
    transform.translation.z = transform.translation.z.clamp(-ARENA_HALF_SIZE + 1.0, ARENA_HALF_SIZE - 1.0);
}

fn follow_camera(
    time: Res<Time>,
    player_query: Query<&Transform, (With<Player>, Without<Camera3d>)>,
    mut camera_query: Query<&mut Transform, (With<Camera3d>, Without<Player>)>,
) {
    let (Ok(player), Ok(mut camera)) = (player_query.get_single(), camera_query.get_single_mut()) else { return; };
    let target = player.translation + Vec3::new(0.0, 1.2, 0.0);
    let desired = player.translation + Vec3::new(0.0, 7.0, 10.5);
    let smoothing = 1.0 - (-5.0 * time.delta_seconds()).exp();
    camera.translation = camera.translation.lerp(desired, smoothing);
    camera.look_at(target, Vec3::Y);
}
