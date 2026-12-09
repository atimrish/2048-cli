use std::io::{self, Stdout, Write, stdout};
mod cells;

use cells::Cells;
use crossterm::event::{KeyCode, KeyModifiers};
use crossterm::{cursor, event, execute, queue, style, terminal};

enum Direction {
    Up,
    Down,
    Left,
    Right,
}

fn main() -> io::Result<()> {
    let mut stdout = stdout();
    execute!(
        stdout,
        cursor::SavePosition,
        terminal::EnterAlternateScreen,
        cursor::Hide
    )
    .expect("failed to save cursor position");
    terminal::enable_raw_mode().expect("failed to enable raw mode");

    let mut is_game_over = false;
    let mut score = 0;

    let mut cells = Cells::new();
    cells.spawn();
    cells.spawn();
    render_game(&mut stdout, &cells, &score, &is_game_over);

    loop {
        match event::read() {
            Ok(event::Event::Key(e)) => {
                match e.code {
                    KeyCode::Char('c') if e.modifiers.contains(KeyModifiers::CONTROL) => break,
                    KeyCode::Up => move_cells(
                        Direction::Up,
                        &mut cells,
                        &mut stdout,
                        &mut score,
                        &mut is_game_over,
                    ),
                    KeyCode::Down => move_cells(
                        Direction::Down,
                        &mut cells,
                        &mut stdout,
                        &mut score,
                        &mut is_game_over,
                    ),
                    KeyCode::Left => move_cells(
                        Direction::Left,
                        &mut cells,
                        &mut stdout,
                        &mut score,
                        &mut is_game_over,
                    ),
                    KeyCode::Right => move_cells(
                        Direction::Right,
                        &mut cells,
                        &mut stdout,
                        &mut score,
                        &mut is_game_over,
                    ),
                    _ => continue,
                };
            }
            Ok(_) => {}
            Err(e) => execute!(stdout, style::Print(e)).expect("failed to write"),
        }
    }

    execute!(
        stdout,
        cursor::RestorePosition,
        terminal::LeaveAlternateScreen,
        cursor::Show
    )
    .expect("failed to restore position");
    terminal::disable_raw_mode().expect("failed to disable raw mode");

    Ok(())
}

fn move_cells(
    dir: Direction,
    cells: &mut Cells,
    stdout: &mut Stdout,
    score: &mut u32,
    is_game_over: &mut bool,
) {
    if *is_game_over {
        return;
    }

    let info = match dir {
        Direction::Up => cells.move_up(),
        Direction::Down => cells.move_down(),
        Direction::Left => cells.move_left(),
        Direction::Right => cells.move_right(),
    };

    if !info.changed {
        return;
    }

    *score += info.score;
    cells.spawn();
    *is_game_over = !cells.has_possible_moves();
    render_game(stdout, cells, score, is_game_over);
}

fn render_game(stdout: &mut Stdout, cells: &Cells, score: &u32, is_game_over: &bool) {
    let scoreboard = format!("score: {}", score) + if *is_game_over { " | game over" } else { "" };
    queue!(stdout, cursor::MoveTo(0, 0), style::Print(scoreboard)).expect("failed to queue");
    cells.write_buffer(stdout, 0, 1);
    stdout.flush().expect("failed to flush");
}
