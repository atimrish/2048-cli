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

    pub fn spawn(&mut self) {
        let mut free: Vec<(usize, usize)> = Vec::new();

        for (y, row) in self.0.iter().enumerate() {
            for (x, cell) in row.iter().enumerate() {
                if *cell == 0 {
                    free.push((x, y));
                }
            }
        }

        let rand_index = rand::random_range(..free.len());
        let (rand_x, rand_y) = free[rand_index];
        let rand_value = if rand::random_bool(0.9) { 2u32 } else { 4u32 };
        self.0[rand_y][rand_x] = rand_value;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spawn_1() {
        let mut cells = Cells::new();
        cells.spawn();
        let filtered = cells.0.iter().flatten().filter(|cell| **cell == 0);
        assert_eq!(filtered.count(), 15);
    }

    #[test]
    fn spawn_2() {
        let mut cells = Cells::new();
        cells.spawn();
        cells.spawn();
        let filtered = cells.0.iter().flatten().filter(|cell| **cell == 0);
        assert_eq!(filtered.count(), 14);
    }

    #[test]
    fn spawn_3() {
        let mut cells = Cells::new();
        cells.spawn();
        cells.spawn();
        cells.spawn();
        let filtered = cells.0.iter().flatten().filter(|cell| **cell == 0);
        assert_eq!(filtered.count(), 13);
    }

    #[test]
    fn spawn_4() {
        let mut cells = Cells::new();
        cells.spawn();
        cells.spawn();
        cells.spawn();
        cells.spawn();
        let filtered = cells.0.iter().flatten().filter(|cell| **cell == 0);
        assert_eq!(filtered.count(), 12);
    }

    #[test]
    fn spawn_5() {
        let mut cells = Cells::new();
        cells.spawn();
        cells.spawn();
        cells.spawn();
        cells.spawn();
        cells.spawn();
        let filtered = cells.0.iter().flatten().filter(|cell| **cell == 0);
        assert_eq!(filtered.count(), 11);
    }

    #[test]
    fn spawn_6() {
        let mut cells = Cells::new();
        cells.spawn();
        cells.spawn();
        cells.spawn();
        cells.spawn();
        cells.spawn();
        cells.spawn();
        let filtered = cells.0.iter().flatten().filter(|cell| **cell == 0);
        assert_eq!(filtered.count(), 10);
    }

    #[test]
    fn spawn_7() {
        let mut cells = Cells::new();
        cells.spawn();
        cells.spawn();
        cells.spawn();
        cells.spawn();
        cells.spawn();
        cells.spawn();
        cells.spawn();
        let filtered = cells.0.iter().flatten().filter(|cell| **cell == 0);
        assert_eq!(filtered.count(), 9);
    }

    #[test]
    fn spawn_8() {
        let mut cells = Cells::new();
        cells.spawn();
        cells.spawn();
        cells.spawn();
        cells.spawn();
        cells.spawn();
        cells.spawn();
        cells.spawn();
        cells.spawn();
        let filtered = cells.0.iter().flatten().filter(|cell| **cell == 0);

        assert_eq!(filtered.count(), 8);
    }
}
