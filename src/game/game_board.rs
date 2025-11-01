use std::slice::Iter;
use CellType::*;

pub const ROWS: usize = 7;
pub const COLS: usize = 7;

#[derive(PartialEq, Copy, Clone)]
pub enum CellType {
    Red,
    Yellow,
    Empty,
    RedHover,
    YellowHover
}

impl CellType {
    pub fn class_name(&self) -> String {
        match self {
            Red => "red-cell",
            Yellow => "yellow-cell",
            Empty => "empty-cell",
            RedHover => "red-cell hover-cell",
            YellowHover => "yellow-cell hover-cell"
        }.to_string()
    }
}

#[derive(PartialEq, Clone)]
pub struct GameBoard {
    pub move_history: Vec<usize>,
    pub grid: [[CellType; ROWS]; COLS],
    col_heights: [usize; COLS],
    player_hover: CellType,
    has_active_game: bool,
}

#[derive(PartialEq, Clone)]
pub struct Turn {
    pub first_player_move: usize,
    pub second_player_move: Option<usize>,
}

impl GameBoard {
    pub fn empty() -> Self {
        Self {
            grid: [[Empty; ROWS]; COLS],
            col_heights: [0; COLS],
            move_history: Vec::new(),
            player_hover: Empty,
            has_active_game: false,
        }
    }

    pub fn new_game(player_first: bool) -> Self {
        let mut game = Self::empty();

        game.has_active_game = true;
        game.player_hover = if player_first {
            RedHover
        } else {
            YellowHover
        };
        
        game
    }
    
    pub fn get_turn_history(&self) -> Vec<Turn> {
        let move_history = &self.move_history;
        let total_moves = move_history.len();
        let mut turns = Vec::with_capacity(move_history.len() + 1 >> 1);
        
        for i in (0..total_moves - 1).step_by(2) {
            turns.push(Turn {
                first_player_move: move_history[i],
                second_player_move: Some(move_history[i + 1]),
            });
        }
        
        if (total_moves & 1) == 1 {
            turns.push(Turn {
                first_player_move: move_history[total_moves - 1],
                second_player_move: None,
            })
        }
        
        turns
    }

    pub fn play_move(&mut self, col_idx: usize) -> bool {
        if !self.has_active_game || col_idx >= COLS {
            return false
        }

        let col_height = self.col_heights[col_idx];

        if col_height >= ROWS {
            return false
        }
        
        let piece = [Red, Yellow][self.move_history.len() & 1];
        let col = &mut self.grid[col_idx];

        if col_height < COLS - 1 && col[col_height] == self.player_hover {
            col[col_height + 1] = self.player_hover;
        }

        col[col_height] = piece;
        self.col_heights[col_idx] += 1;
        self.move_history.push(col_idx);
        
        true
    }

    pub fn set_hover(&mut self, col_idx: usize) {
        if !self.has_active_game {
            return
        }

        for (i, col) in self.grid.iter_mut().enumerate() {
            let col_height = self.col_heights[i];

            if col_height != ROWS {
                col[col_height] = if i == col_idx {
                    self.player_hover
                } else {
                    Empty
                };
            }
        }
    }

    pub fn clear_hover(&mut self, col_idx: usize) {
        self.grid[col_idx][self.col_heights[col_idx]] = Empty;
    }
}
