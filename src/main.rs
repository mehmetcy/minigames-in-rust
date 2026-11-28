use macroquad::prelude::*;

use std::collections::LinkedList;

// The playfield is made up of 16 x 16 squares.
const SQUARES: i16 = 16;

// Represents a position on the board as (x, y).
type Point = (i16, i16);

// Stores the snake's head, body, and direction of movement.
struct Snake {
    head: Point,
    body: LinkedList<Point>,
    dir: Point,
}

#[derive(PartialEq)]
// Tracks which screen or state the game is currently in.
enum GameState {
    Start,
    Playing,
    Paused,
    GameOver,
}

#[macroquad::main("Snake")]
async fn main() {
    // The snake starts facing right with an empty body.
    let mut snake = Snake {
        head: (0, 0),
        dir: (1, 0),
        body: LinkedList::new(),
    };
    // Place the fruit at a random square within the board.
    let mut fruit: Point = (rand::gen_range(0, SQUARES), rand::gen_range(0, SQUARES));
    let mut score = 0;
    let mut speed = 0.3;
    // Used to update movement at intervals instead of every frame.
    let mut last_update = get_time();
    // Prevents the snake from changing direction more than once per step.
    let mut navigation_lock = false;
    let mut state = GameState::Start;

    // These direction vectors are added to the head position on each step.
    let up = (0, -1);
    let down = (0, 1);
    let right = (1, 0);
    let left = (-1, 0);

    // The game loop handles input, updates the state, and draws the screen.
    loop {
        match state {
            GameState::Start => {
                // Start the game from the title screen.
                if is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::Space) {
                    state = GameState::Playing;
                    last_update = get_time();
                }
            }
            GameState::Playing => {
                // Pause or restart while the game is running.
                if is_key_pressed(KeyCode::P) || is_key_pressed(KeyCode::Escape) {
                    state = GameState::Paused;
                } else if is_key_pressed(KeyCode::R) {
                    snake = Snake {
                        head: (0, 0),
                        dir: (1, 0),
                        body: LinkedList::new(),
                    };
                    fruit = (rand::gen_range(0, SQUARES), rand::gen_range(0, SQUARES));
                    score = 0;
                    speed = 0.3;
                    last_update = get_time();
                    navigation_lock = false;
                }

                // Disallow reversing direction so the snake cannot turn into itself.
                if is_key_down(KeyCode::Right) && snake.dir != left && !navigation_lock {
                    snake.dir = right;
                    navigation_lock = true;
                } else if is_key_down(KeyCode::Left) && snake.dir != right && !navigation_lock {
                    snake.dir = left;
                    navigation_lock = true;
                } else if is_key_down(KeyCode::Up) && snake.dir != down && !navigation_lock {
                    snake.dir = up;
                    navigation_lock = true;
                } else if is_key_down(KeyCode::Down) && snake.dir != up && !navigation_lock {
                    snake.dir = down;
                    navigation_lock = true;
                }

                // Move the snake one square when the timer expires.
                if get_time() - last_update > speed {
                    last_update = get_time();
                    // The old head position becomes the first body segment.
                    snake.body.push_front(snake.head);
                    snake.head = (snake.head.0 + snake.dir.0, snake.head.1 + snake.dir.1);
                    if snake.head == fruit {
                        // The snake grows because its tail does not shrink after eating.
                        fruit = (rand::gen_range(0, SQUARES), rand::gen_range(0, SQUARES));
                        score += 100;
                        speed *= 0.9;
                    } else {
                        // Keep the snake the same length when it does not eat.
                        snake.body.pop_back();
                    }
                    // Leaving the board ends the game.
                    if snake.head.0 < 0
                        || snake.head.1 < 0
                        || snake.head.0 >= SQUARES
                        || snake.head.1 >= SQUARES
                    {
                        state = GameState::GameOver;
                    }
                    // Check whether the head has hit any part of the body.
                    for (x, y) in &snake.body {
                        if *x == snake.head.0 && *y == snake.head.1 {
                            state = GameState::GameOver;
                        }
                    }
                    navigation_lock = false;
                }
            }
            GameState::Paused => {
                // Resume the game or reset it.
                if is_key_pressed(KeyCode::P)
                    || is_key_pressed(KeyCode::Escape)
                    || is_key_pressed(KeyCode::Space)
                {
                    state = GameState::Playing;
                    last_update = get_time();
                } else if is_key_pressed(KeyCode::R) {
                    snake = Snake {
                        head: (0, 0),
                        dir: (1, 0),
                        body: LinkedList::new(),
                    };
                    fruit = (rand::gen_range(0, SQUARES), rand::gen_range(0, SQUARES));
                    score = 0;
                    speed = 0.3;
                    last_update = get_time();
                    navigation_lock = false;
                    state = GameState::Playing;
                }
            }
            GameState::GameOver => {
                // Press Enter or R to start a new game.
                if is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::R) {
                    snake = Snake {
                        head: (0, 0),
                        dir: (1, 0),
                        body: LinkedList::new(),
                    };
                    fruit = (rand::gen_range(0, SQUARES), rand::gen_range(0, SQUARES));
                    score = 0;
                    speed = 0.3;
                    last_update = get_time();
                    navigation_lock = false;
                    state = GameState::Playing;
                }
            }
        }

        if state == GameState::Start {
            // Center the title and start instructions on the screen.
            clear_background(DARKGREEN);
            let title = "SNAKE";
            let title_size = 64.;
            let title_measure = measure_text(title, None, title_size as _, 1.0);
            draw_text(
                title,
                screen_width() / 2. - title_measure.width / 2.,
                screen_height() / 2. - 35.,
                title_size,
                LIME,
            );
            let prompt = "Press ENTER or SPACE to start";
            let prompt_size = 24.;
            let prompt_measure = measure_text(prompt, None, prompt_size as _, 1.0);
            draw_text(
                prompt,
                screen_width() / 2. - prompt_measure.width / 2.,
                screen_height() / 2. + 25.,
                prompt_size,
                WHITE,
            );
        } else {
            clear_background(LIGHTGRAY);

            // Center the square board and calculate the pixel size of each cell.
            let game_size = screen_width().min(screen_height());
            let offset_x = (screen_width() - game_size) / 2. + 10.;
            let offset_y = (screen_height() - game_size) / 2. + 10.;
            let sq_size = (screen_height() - offset_y * 2.) / SQUARES as f32;

            draw_rectangle(offset_x, offset_y, game_size - 20., game_size - 20., WHITE);

            // Draw the horizontal and vertical grid lines.
            for i in 1..SQUARES {
                draw_line(
                    offset_x,
                    offset_y + sq_size * i as f32,
                    screen_width() - offset_x,
                    offset_y + sq_size * i as f32,
                    2.,
                    LIGHTGRAY,
                );
            }

            for i in 1..SQUARES {
                draw_line(
                    offset_x + sq_size * i as f32,
                    offset_y,
                    offset_x + sq_size * i as f32,
                    screen_height() - offset_y,
                    2.,
                    LIGHTGRAY,
                );
            }

            // Convert the head, body, and fruit coordinates to pixel positions and draw them.
            draw_rectangle(
                offset_x + snake.head.0 as f32 * sq_size,
                offset_y + snake.head.1 as f32 * sq_size,
                sq_size,
                sq_size,
                DARKGREEN,
            );

            for (x, y) in &snake.body {
                draw_rectangle(
                    offset_x + *x as f32 * sq_size,
                    offset_y + *y as f32 * sq_size,
                    sq_size,
                    sq_size,
                    LIME,
                );
            }

            draw_rectangle(
                offset_x + fruit.0 as f32 * sq_size,
                offset_y + fruit.1 as f32 * sq_size,
                sq_size,
                sq_size,
                GOLD,
            );

            draw_text(format!("SCORE: {score}").as_str(), 10., 20., 20., DARKGRAY);

            if state == GameState::Paused || state == GameState::GameOver {
                // The translucent overlay keeps the board visible behind the message.
                draw_rectangle(
                    0.,
                    0.,
                    screen_width(),
                    screen_height(),
                    Color::new(0., 0., 0., 0.55),
                );
                let (title, prompt) = if state == GameState::Paused {
                    ("PAUSED", "P / ESC / SPACE: resume    R: restart")
                } else {
                    ("GAME OVER", "ENTER / R: play again")
                };
                let title_size = 42.;
                let title_measure = measure_text(title, None, title_size as _, 1.0);
                draw_text(
                    title,
                    screen_width() / 2. - title_measure.width / 2.,
                    screen_height() / 2. - 10.,
                    title_size,
                    WHITE,
                );
                let prompt_size = 20.;
                let prompt_measure = measure_text(prompt, None, prompt_size as _, 1.0);
                draw_text(
                    prompt,
                    screen_width() / 2. - prompt_measure.width / 2.,
                    screen_height() / 2. + 30.,
                    prompt_size,
                    WHITE,
                );
            }
        }
        // Yield to Macroquad before drawing the next frame.
        next_frame().await;
    }
}
