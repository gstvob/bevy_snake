use bevy::{prelude::*, window::WindowResolution};

const WIDTH: f32 = 800.0;
const HEIGHT: f32 = 600.0;
const GRID_SIZE: f32 = 40.0;

#[derive(PartialEq)]
enum Direction {
    UP, RIGHT, DOWN, LEFT
}

#[derive(Component)]
struct SegmentData {
    x: f32,
    y: f32,
}

#[derive(Component)]
struct FoodPosition;

#[derive(Resource)]
struct Snake {
    segments: Vec<Entity>,
    direction: Direction
}

#[derive(Resource)]
struct MoveTimer(Timer);

#[derive(Resource)]
struct Food {
    x: f32, 
    y: f32,
    eaten: bool,
}

fn init(
    mut food: ResMut<Food>,
    mut commands: Commands, 
    mut snake: ResMut<Snake>,
    mut meshes: ResMut<Assets<Mesh>>, 
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    commands.spawn(Camera2d);
    
    food.x = rand::random_range(0..(WIDTH / GRID_SIZE) as i32) as f32;
    food.y = rand::random_range(0..(WIDTH / GRID_SIZE) as i32) as f32;
    food.eaten = false;
    
    let initial_segment_data = [
        (true, 5.0, 5.0),
        (false, 4.0, 5.0),
        (false, 3.0, 5.0)
    ];

    commands.spawn((Mesh2d(meshes.add(Rectangle::new(GRID_SIZE, GRID_SIZE))),
        MeshMaterial2d(materials.add(Color::linear_rgb(1.0, 1.0, 0.0))),
        Transform::from_xyz(
            (food.x * GRID_SIZE) - WIDTH / 2.0,
            (food.y * GRID_SIZE) - HEIGHT / 2.0,
            1.0,
        ),
        FoodPosition,
    ),);
    for (is_head, x, y) in initial_segment_data {
        let color: Color = if is_head {
            Color::linear_rgb(1.0, 0.0, 0.0)
        } else {
            Color::linear_rgb(0.0, 1.0, 0.0)
        };

        let entity = commands.spawn((Mesh2d(meshes.add(Rectangle::new(GRID_SIZE, GRID_SIZE))),
            MeshMaterial2d(materials.add(color)),
            Transform::from_xyz(
                (x * GRID_SIZE) - WIDTH / 2.0,
                (y * GRID_SIZE) - HEIGHT / 2.0,
                0.0,
            ),
            SegmentData {x, y },)).id();
        snake.segments.push(entity);

    }
}

fn handle_input(keys: Res<ButtonInput<KeyCode>>, mut snake: ResMut<Snake>) {
    if keys.just_pressed(KeyCode::ArrowLeft) && snake.direction != Direction::RIGHT {
        snake.direction = Direction::LEFT;
    } else if keys.just_pressed(KeyCode::ArrowRight) && snake.direction != Direction::LEFT {
        snake.direction = Direction::RIGHT;
    } else if keys.just_pressed(KeyCode::ArrowUp) && snake.direction != Direction::DOWN {
        snake.direction = Direction::UP;
    } else if keys.just_pressed(KeyCode::ArrowDown) && snake.direction != Direction::UP {
        snake.direction = Direction::DOWN;
    }
}

fn move_snake(
    snake: Res<Snake>,
    timer: Res<Time>,
    mut move_timer: ResMut<MoveTimer>,
    mut query: Query<(&mut SegmentData, &mut Transform)>
) {
    if move_timer.0.tick(timer.delta()).just_finished() {
        for i in (1..snake.segments.len()).rev() {
            let leading_segment_position = {
                let leading_segment = query.get(snake.segments[i-1]).unwrap();
                Vec2::new(leading_segment.0.x, leading_segment.0.y)
            };
            let mut segment  = query.get_mut(snake.segments[i]).unwrap();
            
            segment.0.x = leading_segment_position.x;
            segment.0.y = leading_segment_position.y;
            segment.1.translation = Vec3::new((segment.0.x * GRID_SIZE) - WIDTH / 2.0, (segment.0.y * GRID_SIZE) - HEIGHT / 2.0, 0.0);
        }
        
        let mut head: (Mut<'_, SegmentData>, Mut<'_, Transform>) = query.get_mut(snake.segments[0]). unwrap();
        match snake.direction {
            Direction::UP => head.0.y += 1.0,
            Direction::LEFT => head.0.x -= 1.0,
            Direction::DOWN => head.0.y -= 1.0,
            Direction::RIGHT => head.0.x += 1.0
        };
        
        if head.1.translation.x > WIDTH / 2.0 {
            head.0.x = 0.0;
        } else if head.1.translation.x < -WIDTH/2.0 {
            head.0.x = WIDTH / GRID_SIZE;
        } else if head.1.translation.y > HEIGHT / 2.0 {
            head.0.y = 0.0;
        } else if head.1.translation.y < -HEIGHT/2.0 {
            head.0.y = HEIGHT/GRID_SIZE;
        }
        head.1.translation = Vec3::new((head.0.x * GRID_SIZE) - WIDTH / 2.0, (head.0.y * GRID_SIZE) - HEIGHT / 2.0, 0.0);
    }
}

fn spawn_food(
    mut food: ResMut<Food>,
    mut query: Query<(&mut FoodPosition, &mut Transform)>
) {
    if !food.eaten {
        return;
    }
    let mut food_data = query.single_mut().unwrap();
    food.x = rand::random_range(1..((WIDTH / GRID_SIZE) - 1.0) as i32) as f32;
    food.y = rand::random_range(1..((HEIGHT / GRID_SIZE) - 1.0) as i32) as f32;
    food.eaten = false;

    food_data.1.translation = Vec3::new((food.x * GRID_SIZE) - WIDTH / 2.0, (food.y * GRID_SIZE) - HEIGHT / 2.0, 0.0);
}

fn check_collisions(
    query: Query<(&SegmentData, &Transform)>,
    mut commands: Commands,
    mut snake: ResMut<Snake>,
    mut food: ResMut<Food>,
    mut meshes: ResMut<Assets<Mesh>>, 
    mut materials: ResMut<Assets<ColorMaterial>>,

) {
    let head: (&SegmentData, &Transform) = query.get(snake.segments[0]).unwrap();
    let last_segment = query.get(*snake.segments.last().expect("No element")).unwrap();

    if food.x == head.0.x && food.y == head.0.y {
        food.eaten = true;
        let entity = commands.spawn((Mesh2d(meshes.add(Rectangle::new(GRID_SIZE, GRID_SIZE))),
            MeshMaterial2d(materials.add(Color::linear_rgb(0.0, 1.0, 0.0))),
            Transform::from_xyz(
                (last_segment.0.x * GRID_SIZE) - WIDTH / 2.0,
                (last_segment.0.y * GRID_SIZE) - HEIGHT / 2.0,
                0.0,
            ),
            SegmentData {x: last_segment.0.x, y: last_segment.0.y },)).id();
        snake.segments.push(entity);
    }
}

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
        .insert_resource(Snake{segments: Vec::new(), direction: Direction::RIGHT})
        .insert_resource(MoveTimer(Timer::from_seconds(0.1, TimerMode::Repeating)))
        .insert_resource(Food{x: 0.0, y: 0.0, eaten: false})
        .add_systems(Startup, init)
        .add_systems(Update, (spawn_food, handle_input, move_snake, check_collisions).chain())
        .run();
}
