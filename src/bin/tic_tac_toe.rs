use macroquad::prelude::*;

const WINNING_LINES: [[usize; 3]; 8] = [
    [0, 1, 2],
    [3, 4, 5],
    [6, 7, 8],
    [0, 3, 6],
    [1, 4, 7],
    [2, 5, 8],
    [0, 4, 8],
    [2, 4, 6],
];

#[derive(Clone, Copy, PartialEq)]
enum Player {
    X,
    O,
}

impl Player {
    fn other(self) -> Self {
        match self {
            Self::X => Self::O,
            Self::O => Self::X,
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::X => "X",
            Self::O => "O",
        }
    }
}

#[macroquad::main("Tic Tac Toe")]
async fn main() {
    let mut board: [Option<Player>; 9] = [None; 9];
    let mut current_player = Player::X;
    let mut winner = None;
    let mut is_draw = false;
    let mut x_score = 0;
    let mut o_score = 0;
    let mut draws = 0;

    loop {
        if is_key_pressed(KeyCode::R)
            || ((winner.is_some() || is_draw) && is_key_pressed(KeyCode::Enter))
        {
            board = [None; 9];
            current_player = Player::X;
            winner = None;
            is_draw = false;
        }

        let board_size = (screen_width() - 40.)
            .min(screen_height() - 190.)
            .min(540.)
            .max(0.);
        let board_x = (screen_width() - board_size) / 2.;
        let board_y = (screen_height() - board_size) / 2. + 45.;

        if winner.is_none()
            && !is_draw
            && board_size > 0.
            && is_mouse_button_pressed(MouseButton::Left)
        {
            let (mouse_x, mouse_y) = mouse_position();
            if mouse_x >= board_x
                && mouse_x < board_x + board_size
                && mouse_y >= board_y
                && mouse_y < board_y + board_size
            {
                let cell_size = board_size / 3.;
                let column = ((mouse_x - board_x) / cell_size) as usize;
                let row = ((mouse_y - board_y) / cell_size) as usize;
                let index = row * 3 + column;

                if board[index].is_none() {
                    board[index] = Some(current_player);
                    winner = WINNING_LINES.iter().find_map(|line| {
                        let [a, b, c] = *line;
                        if board[a].is_some() && board[a] == board[b] && board[b] == board[c] {
                            board[a]
                        } else {
                            None
                        }
                    });
                    if let Some(player) = winner {
                        match player {
                            Player::X => x_score += 1,
                            Player::O => o_score += 1,
                        }
                    }
                    is_draw = winner.is_none() && board.iter().all(Option::is_some);
                    if is_draw {
                        draws += 1;
                    }
                    if winner.is_none() && !is_draw {
                        current_player = current_player.other();
                    }
                }
            }
        }

        clear_background(Color::from_rgba(24, 32, 45, 255));
        draw_centered("TIC TAC TOE", 42., 38., WHITE);
        draw_centered(
            &format!("SCORE   X: {x_score}    O: {o_score}    DRAWS: {draws}"),
            78.,
            20.,
            GOLD,
        );
        let status = if let Some(player) = winner {
            format!("Player {} wins!", player.label())
        } else if is_draw {
            "It's a draw!".to_owned()
        } else {
            format!("Player {}'s turn", current_player.label())
        };
        draw_centered(&status, 111., 24., SKYBLUE);

        draw_rectangle(board_x, board_y, board_size, board_size, WHITE);
        let cell_size = board_size / 3.;
        for line in 1..3 {
            let position = line as f32 * cell_size;
            draw_line(
                board_x + position,
                board_y,
                board_x + position,
                board_y + board_size,
                5.,
                DARKGRAY,
            );
            draw_line(
                board_x,
                board_y + position,
                board_x + board_size,
                board_y + position,
                5.,
                DARKGRAY,
            );
        }

        for (index, cell) in board.iter().enumerate() {
            let Some(player) = cell else {
                continue;
            };
            let column = index % 3;
            let row = index / 3;
            let center_x = board_x + (column as f32 + 0.5) * cell_size;
            let center_y = board_y + (row as f32 + 0.5) * cell_size;
            let inset = cell_size * 0.24;

            match player {
                Player::X => {
                    draw_line(
                        center_x - inset,
                        center_y - inset,
                        center_x + inset,
                        center_y + inset,
                        8.,
                        BLUE,
                    );
                    draw_line(
                        center_x + inset,
                        center_y - inset,
                        center_x - inset,
                        center_y + inset,
                        8.,
                        BLUE,
                    );
                }
                Player::O => {
                    draw_circle_lines(center_x, center_y, cell_size * 0.29, 8., ORANGE);
                }
            }
        }

        let instructions = if winner.is_some() || is_draw {
            "R / ENTER: play again"
        } else {
            "Click a cell to play    R: restart"
        };
        draw_centered(
            instructions,
            (board_y + board_size + 30.).min(screen_height() - 24.),
            18.,
            LIGHTGRAY,
        );

        let credit = "developed by: mehmetcy";
        let credit_size = 12.;
        let credit_width = measure_text(credit, None, credit_size as u16, 1.).width;
        draw_text(
            credit,
            screen_width() - credit_width - 8.,
            screen_height() - 6.,
            credit_size,
            GRAY,
        );

        next_frame().await;
    }
}

fn draw_centered(text: &str, y: f32, font_size: f32, color: Color) {
    let dimensions = measure_text(text, None, font_size as u16, 1.);
    draw_text(
        text,
        (screen_width() - dimensions.width) / 2.,
        y,
        font_size,
        color,
    );
}
