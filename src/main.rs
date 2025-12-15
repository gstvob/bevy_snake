use bevy::{prelude::*, window::WindowResolution};
use bevy::sprite_render::{Wireframe2dConfig, Wireframe2dPlugin};

const WIDTH: f32 = 800.0;
const HEIGHT: f32 = 600.0;
const GRID_SIZE: f32 = 40.0;

struct Segment {
    is_head: bool,
    x: f32,
    y: f32,
}

#[derive(Resource)]
struct Snake {
    segments: Vec<Segment>,
}


fn init(mut commands: Commands, mut snake: ResMut<Snake>) {
    commands.spawn(Camera2d);
    snake.segments.push(Segment {
        is_head: true,
        x: 5.0,
        y: 5.0,
    });
    snake.segments.push(Segment {
        is_head: false,
        x: 4.0,
        y: 5.0,
    });
    snake.segments.push(Segment {
        is_head: false,
        x: 3.0,
        y: 5.0,
    });
}

fn render_snake(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>, 
    mut materials: ResMut<Assets<ColorMaterial>>,
    snake: Res<Snake>) {
    for segment in &snake.segments {
        let color: Color = {
            if segment.is_head {Color::linear_rgb(1.0, 0.0, 0.0)}
            else { Color::linear_rgb(0.0, 1.0, 0.0)}
        };
        
        println!("snake segment grid pos {} {}", segment.x, segment.y);

        commands.spawn((
            Mesh2d(meshes.add(Rectangle::new(GRID_SIZE as f32, GRID_SIZE as f32))),
            MeshMaterial2d(materials.add(color)),
            Transform::from_xyz(
                (segment.x * GRID_SIZE) - WIDTH / 2.0,
                (segment.y * GRID_SIZE) - HEIGHT / 2.0,
                0.0,
            ),
        ));
    }
}

/* fn move_segments(mut snake: ResMut<Snake>) {
    println!("snake size {}", snake.segments.len())
}
 */

 fn main() {

    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                resolution: WindowResolution::new(WIDTH as u32, HEIGHT as u32), 
                resizable: false,
                ..default()
            }),
            ..default()
        }))
        .insert_resource(Snake{segments: Vec::new()})
        .add_systems(Startup, (init, render_snake).chain())
        .run();
}
