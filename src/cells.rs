use std::io::{Stdout, Write};

use crossterm::{
    cursor, queue,
    style::{self, Color, Stylize},
};

pub struct Cells([[u32; 4]; 4]);

impl Cells {
    pub fn new() -> Self {
        Cells([[0u32; 4]; 4])
    }

    pub fn render(&self, stdout: &mut Stdout) {
        let print_header = "┏━━━━━━━━━┳━━━━━━━━━┳━━━━━━━━━┳━━━━━━━━━┓";
        let print_spacer = "┃         ┃         ┃         ┃         ┃";
        let print_border = "┣━━━━━━━━━╋━━━━━━━━━╋━━━━━━━━━╋━━━━━━━━━┫";
        let print_footer = "┗━━━━━━━━━┻━━━━━━━━━┻━━━━━━━━━┻━━━━━━━━━┛";

        queue!(
            stdout,
            cursor::MoveTo(0, 0),
            style::PrintStyledContent(print_header.with(Color::DarkGrey).on(Color::White)),
            cursor::MoveToNextLine(1)
        )
        .expect("failed to queue");

        for (y, row) in self.0.iter().enumerate() {
            let print_row = format!("┃{:^9}┃{:^9}┃{:^9}┃{:^9}┃", row[0], row[1], row[2], row[3]);
            let print_last = if y == 3 { print_footer } else { print_border };

            queue!(
                stdout,
                style::PrintStyledContent(print_spacer.with(Color::DarkGrey).on(Color::White)),
                cursor::MoveToNextLine(1),
                style::PrintStyledContent(print_row.with(Color::DarkGrey).on(Color::White)),
                cursor::MoveToNextLine(1),
                style::PrintStyledContent(print_spacer.with(Color::DarkGrey).on(Color::White)),
                cursor::MoveToNextLine(1),
                style::PrintStyledContent(print_last.with(Color::DarkGrey).on(Color::White)),
                cursor::MoveToNextLine(1),
            )
            .expect("failed to queue");
        }

        stdout.flush().expect("failed to flush");
    }
}
