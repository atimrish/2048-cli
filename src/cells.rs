use std::io::{Stdout, Write};

use crossterm::{
    cursor, queue,
    style::{self, Color, Stylize},
};

pub struct Cells([[u32; 4]; 4]);
pub struct CellsMoveInfo {
    pub score: u32,
    pub changed: bool,
}

impl Cells {
    pub fn new() -> Self {
        Cells([[0u32; 4]; 4])
    }

    pub fn write_buffer(&self, stdout: &mut Stdout, x: u16, y: u16) {
        let print_header = "┏━━━━━━━━━┳━━━━━━━━━┳━━━━━━━━━┳━━━━━━━━━┓";
        let print_spacer = "┃         ┃         ┃         ┃         ┃";
        let print_border = "┣━━━━━━━━━╋━━━━━━━━━╋━━━━━━━━━╋━━━━━━━━━┫";
        let print_footer = "┗━━━━━━━━━┻━━━━━━━━━┻━━━━━━━━━┻━━━━━━━━━┛";

        queue!(
            stdout,
            cursor::MoveTo(x, y),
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

        if free.len() == 0 {
            return;
        }

        let rand_index = rand::random_range(..free.len());
        let (rand_x, rand_y) = free[rand_index];
        let rand_value = if rand::random_bool(0.9) { 2u32 } else { 4u32 };
        self.0[rand_y][rand_x] = rand_value;
    }

    pub fn move_left(&mut self) -> CellsMoveInfo {
        let mut score = 0;
        let mut changed = false;

        for row in self.0.iter_mut() {
            let mut stack_index = 99;

            for abs_x in 1..row.len() {
                for move_x in (1..=abs_x).rev() {
                    if row[move_x] == 0 {
                        break;
                    }

                    if row[move_x - 1] == 0 {
                        row[move_x - 1] = row[move_x];
                        row[move_x] = 0;
                        changed = true;
                        continue;
                    }

                    if row[move_x - 1] == row[move_x]
                        && move_x - 1 != stack_index
                        && move_x != stack_index
                    {
                        let result = row[move_x - 1] + row[move_x];
                        score += result;
                        row[move_x - 1] = result;
                        row[move_x] = 0;
                        stack_index = move_x - 1;
                        changed = true;
                        break;
                    }
                }
            }
        }

        CellsMoveInfo { score, changed }
    }

    pub fn move_right(&mut self) -> CellsMoveInfo {
        let mut score = 0;
        let mut changed = false;

        for row in self.0.iter_mut() {
            let mut stack_index = 99;

            for abs_x in (0..row.len() - 1).rev() {
                for move_x in abs_x..(row.len() - 1) {
                    if row[move_x] == 0 {
                        break;
                    }

                    if row[move_x + 1] == 0 {
                        row[move_x + 1] = row[move_x];
                        row[move_x] = 0;
                        changed = true;
                        continue;
                    }

                    if row[move_x + 1] == row[move_x]
                        && stack_index != move_x
                        && stack_index != move_x + 1
                    {
                        let result = row[move_x + 1] + row[move_x];
                        score += result;
                        row[move_x + 1] = result;
                        row[move_x] = 0;
                        stack_index = move_x + 1;
                        changed = true;
                        break;
                    }
                }
            }
        }

        CellsMoveInfo { score, changed }
    }

    pub fn move_up(&mut self) -> CellsMoveInfo {
        let mut score = 0;
        let mut changed = false;

        for x in 0..self.0.len() {
            let mut stack_index = 99;

            for abs_y in 1..self.0.len() {
                for move_y in (1..=abs_y).rev() {
                    if self.0[move_y][x] == 0 {
                        break;
                    }

                    if self.0[move_y - 1][x] == 0 {
                        self.0[move_y - 1][x] = self.0[move_y][x];
                        self.0[move_y][x] = 0;
                        changed = true;
                        continue;
                    }

                    if self.0[move_y - 1][x] == self.0[move_y][x]
                        && move_y != stack_index
                        && move_y - 1 != stack_index
                    {
                        let result = self.0[move_y - 1][x] + self.0[move_y][x];
                        self.0[move_y - 1][x] = result;
                        self.0[move_y][x] = 0;
                        score += result;
                        stack_index = move_y - 1;
                        changed = true;
                        break;
                    }
                }
            }
        }

        CellsMoveInfo { score, changed }
    }

    pub fn move_down(&mut self) -> CellsMoveInfo {
        let mut score = 0;
        let mut changed = false;

        for x in 0..self.0.len() {
            let mut stack_index = 99;

            for abs_y in (0..self.0.len() - 1).rev() {
                for move_y in abs_y..(self.0.len() - 1) {
                    if self.0[move_y][x] == 0 {
                        break;
                    }

                    if self.0[move_y + 1][x] == 0 {
                        self.0[move_y + 1][x] = self.0[move_y][x];
                        self.0[move_y][x] = 0;
                        changed = true;
                        continue;
                    }

                    if self.0[move_y][x] == self.0[move_y + 1][x]
                        && stack_index != move_y
                        && stack_index != move_y + 1
                    {
                        let result = self.0[move_y + 1][x] + self.0[move_y][x];
                        self.0[move_y + 1][x] = result;
                        self.0[move_y][x] = 0;
                        score += result;
                        stack_index = move_y + 1;
                        changed = true;
                        break;
                    }
                }
            }
        }

        CellsMoveInfo { score, changed }
    }

    pub fn has_possible_moves(&self) -> bool {
        let len = self.0.len();

        for y in 0..len {
            for x in 0..len {
                if self.0[y][x] == 0 {
                    return true;
                }

                if y + 1 < len && self.0[y][x] == self.0[y + 1][x] {
                    return true;
                }

                if x + 1 < len && self.0[y][x] == self.0[y][x + 1] {
                    return true;
                }
            }
        }

        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spawn() {
        let mut cells = Cells::new();
        let cells_count = 16;

        for i in 1..=cells_count {
            cells.spawn();
            let filtered = cells.0.iter().flatten().filter(|cell| **cell == 0);
            assert_eq!(filtered.count(), cells_count - i);
        }
    }

    #[test]
    fn move_left() {
        //common 1
        let mut cells = Cells([[2, 2, 0, 0], [4, 0, 4, 0], [8, 0, 0, 8], [0, 0, 4, 0]]);
        let expect_cells = Cells([[4, 0, 0, 0], [8, 0, 0, 0], [16, 0, 0, 0], [4, 0, 0, 0]]);
        let info = cells.move_left();

        for (y, _) in cells.0.iter().enumerate() {
            for (x, _) in cells.0[y].iter().enumerate() {
                assert_eq!(cells.0[y][x], expect_cells.0[y][x]);
            }
        }
        assert_eq!(info.score, 28);
        assert!(info.changed);

        //common 2
        let mut cells = Cells([[2, 2, 2, 2], [4, 4, 8, 8], [8, 4, 4, 8], [4, 2, 4, 2]]);
        let expect_cells = Cells([[4, 4, 0, 0], [8, 16, 0, 0], [8, 8, 8, 0], [4, 2, 4, 2]]);
        let info = cells.move_left();

        for (y, _) in cells.0.iter().enumerate() {
            for (x, _) in cells.0[y].iter().enumerate() {
                assert_eq!(cells.0[y][x], expect_cells.0[y][x]);
            }
        }
        assert_eq!(info.score, 40);
        assert!(info.changed);

        //no changes
        let mut cells = Cells([[2, 4, 2, 4], [4, 2, 4, 2], [2, 4, 2, 4], [4, 2, 4, 2]]);
        let expect_cells = Cells([[2, 4, 2, 4], [4, 2, 4, 2], [2, 4, 2, 4], [4, 2, 4, 2]]);
        let info = cells.move_left();

        for (y, _) in cells.0.iter().enumerate() {
            for (x, _) in cells.0[y].iter().enumerate() {
                assert_eq!(cells.0[y][x], expect_cells.0[y][x]);
            }
        }
        assert_eq!(info.score, 0);
        assert!(!info.changed);
    }

    #[test]
    fn move_right() {
        //common 1
        let mut cells = Cells([[2, 2, 0, 0], [4, 0, 4, 0], [8, 0, 0, 8], [0, 0, 4, 0]]);
        let expect_cells = Cells([[0, 0, 0, 4], [0, 0, 0, 8], [0, 0, 0, 16], [0, 0, 0, 4]]);
        let info = cells.move_right();

        for (y, _) in cells.0.iter().enumerate() {
            for (x, _) in cells.0[y].iter().enumerate() {
                assert_eq!(cells.0[y][x], expect_cells.0[y][x]);
            }
        }
        assert_eq!(info.score, 28);
        assert!(info.changed);

        //common 2
        let mut cells = Cells([[2, 2, 2, 2], [4, 4, 8, 8], [8, 4, 4, 8], [4, 2, 4, 2]]);
        let expect_cells = Cells([[0, 0, 4, 4], [0, 0, 8, 16], [0, 8, 8, 8], [4, 2, 4, 2]]);
        let info = cells.move_right();

        for (y, _) in cells.0.iter().enumerate() {
            for (x, _) in cells.0[y].iter().enumerate() {
                assert_eq!(cells.0[y][x], expect_cells.0[y][x]);
            }
        }
        assert_eq!(info.score, 40);
        assert!(info.changed);

        //no changes
        let mut cells = Cells([[2, 4, 2, 4], [4, 2, 4, 2], [2, 4, 2, 4], [4, 2, 4, 2]]);
        let expect_cells = Cells([[2, 4, 2, 4], [4, 2, 4, 2], [2, 4, 2, 4], [4, 2, 4, 2]]);
        let info = cells.move_right();

        for (y, _) in cells.0.iter().enumerate() {
            for (x, _) in cells.0[y].iter().enumerate() {
                assert_eq!(cells.0[y][x], expect_cells.0[y][x]);
            }
        }
        assert_eq!(info.score, 0);
        assert!(!info.changed);
    }

    #[test]
    fn move_up() {
        //common 1
        let mut cells = Cells([[2, 2, 0, 0], [4, 0, 4, 0], [4, 0, 0, 8], [8, 0, 4, 0]]);
        let expect_cells = Cells([[2, 2, 8, 8], [8, 0, 0, 0], [8, 0, 0, 0], [0, 0, 0, 0]]);
        let info = cells.move_up();

        for (y, _) in cells.0.iter().enumerate() {
            for (x, _) in cells.0[y].iter().enumerate() {
                assert_eq!(cells.0[y][x], expect_cells.0[y][x]);
            }
        }
        assert_eq!(info.score, 16);
        assert!(info.changed);

        //common 2
        let mut cells = Cells([[2, 2, 2, 2], [4, 4, 8, 8], [8, 4, 4, 8], [4, 2, 4, 2]]);
        let expect_cells = Cells([[2, 2, 2, 2], [4, 8, 8, 16], [8, 2, 8, 2], [4, 0, 0, 0]]);
        let info = cells.move_up();

        for (y, _) in cells.0.iter().enumerate() {
            for (x, _) in cells.0[y].iter().enumerate() {
                assert_eq!(cells.0[y][x], expect_cells.0[y][x]);
            }
        }
        assert_eq!(info.score, 32);
        assert!(info.changed);

        //no changes
        let mut cells = Cells([[2, 4, 2, 4], [4, 2, 4, 2], [2, 4, 2, 4], [4, 2, 4, 2]]);
        let expect_cells = Cells([[2, 4, 2, 4], [4, 2, 4, 2], [2, 4, 2, 4], [4, 2, 4, 2]]);
        let info = cells.move_up();

        for (y, _) in cells.0.iter().enumerate() {
            for (x, _) in cells.0[y].iter().enumerate() {
                assert_eq!(cells.0[y][x], expect_cells.0[y][x]);
            }
        }
        assert_eq!(info.score, 0);
        assert!(!info.changed);
    }

    #[test]
    fn move_down() {
        //common 1
        let mut cells = Cells([[2, 2, 0, 0], [4, 0, 4, 0], [4, 0, 0, 8], [8, 0, 4, 0]]);
        let expect_cells = Cells([[0, 0, 0, 0], [2, 0, 0, 0], [8, 0, 0, 0], [8, 2, 8, 8]]);
        let info = cells.move_down();

        for (y, _) in cells.0.iter().enumerate() {
            for (x, _) in cells.0[y].iter().enumerate() {
                assert_eq!(cells.0[y][x], expect_cells.0[y][x]);
            }
        }
        assert_eq!(info.score, 16);
        assert!(info.changed);

        //common 2
        let mut cells = Cells([[2, 2, 2, 2], [4, 4, 8, 8], [8, 4, 4, 8], [4, 2, 4, 2]]);
        let expect_cells = Cells([[2, 0, 0, 0], [4, 2, 2, 2], [8, 8, 8, 16], [4, 2, 8, 2]]);
        let info = cells.move_down();

        for (y, _) in cells.0.iter().enumerate() {
            for (x, _) in cells.0[y].iter().enumerate() {
                assert_eq!(cells.0[y][x], expect_cells.0[y][x]);
            }
        }
        assert_eq!(info.score, 32);
        assert!(info.changed);

        //no changes
        let mut cells = Cells([[2, 4, 2, 4], [4, 2, 4, 2], [2, 4, 2, 4], [4, 2, 4, 2]]);
        let expect_cells = Cells([[2, 4, 2, 4], [4, 2, 4, 2], [2, 4, 2, 4], [4, 2, 4, 2]]);
        let info = cells.move_down();

        for (y, _) in cells.0.iter().enumerate() {
            for (x, _) in cells.0[y].iter().enumerate() {
                assert_eq!(cells.0[y][x], expect_cells.0[y][x]);
            }
        }
        assert_eq!(info.score, 0);
        assert!(!info.changed);
    }

    #[test]
    fn has_possible_moves() {
        let cells = Cells([[2, 4, 2, 4], [4, 2, 4, 2], [2, 4, 2, 4], [4, 2, 4, 4]]);
        assert!(cells.has_possible_moves());

        let cells = Cells([[2, 4, 2, 4], [4, 2, 4, 2], [2, 4, 2, 4], [4, 2, 4, 2]]);
        assert!(!cells.has_possible_moves());
    }
}
