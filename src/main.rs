use std::io::{self, stdout};
mod cells;

use cells::Cells;
use crossterm::event::{KeyCode, KeyModifiers};
use crossterm::{cursor, event, execute, style, terminal};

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

    let mut cells = Cells::new();
    cells.spawn();
    cells.spawn();
    cells.render(&mut stdout);

    loop {
        match event::read() {
            Ok(event::Event::Key(e)) => {
                match e.code {
                    KeyCode::Char('c') if e.modifiers.contains(KeyModifiers::CONTROL) => break,
                    KeyCode::Up => {}
                    KeyCode::Down => {}
                    KeyCode::Left => {}
                    KeyCode::Right => {}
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
