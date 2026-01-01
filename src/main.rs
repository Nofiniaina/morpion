use std::io::{self, Write};

const ROW: usize = 3;
const COLUMN: usize = 3;

#[derive(PartialEq)]
enum Mode {
    UNDEFINED,
    SOLO,
    MULTIPLAYER,
}

#[derive(PartialEq, Debug)]
enum PlayerTurn {
    P1,
    P2,
}

#[derive(Clone, Copy, PartialEq)]
enum Cell {
    Empty,
    P1,
    P2,
}

struct Game {
    board: [[Cell; COLUMN]; ROW],
    mode: Mode,
    player1: String,
    player2: String,
    turn: PlayerTurn,
}

impl Game {
    fn init(&mut self) {
        let mut game_mode = String::new();

        println!("Enter game mode : (1) one player / (2) two player :");
        print!(" => ");
        io::stdout().flush().unwrap();
        io::stdin().read_line(&mut game_mode).unwrap();

        let game_mode: u8 = game_mode.trim().parse().unwrap();
        self.mode = match game_mode {
            1 => Mode::SOLO,
            2 => Mode::MULTIPLAYER,
            _ => Mode::UNDEFINED,
        };

        println!("Enter player 1 name :");
        print!(" => ");
        io::stdout().flush().unwrap();
        io::stdin().read_line(&mut self.player1).unwrap();
        normalize(&mut self.player1);

        if self.mode == Mode::MULTIPLAYER {
            println!("Enter player 2 name :");
            print!(" => ");
            io::stdout().flush().unwrap();
            io::stdin().read_line(&mut self.player2).unwrap();
            normalize(&mut self.player2);
        }

        let mut begin = String::new();
        println!("Enter who begin : (1) player1 / (2) player2 :");
        print!(" => ");
        io::stdout().flush().unwrap();
        io::stdin().read_line(&mut begin).unwrap();

        let begin: u8 = begin.trim().parse().unwrap();
        self.turn = match begin {
            1 => PlayerTurn::P1,
            2 => PlayerTurn::P2,
            _ => PlayerTurn::P1,
        };
    }

    fn print_board(&self) {
        println!();
        for row in &self.board {
            for col in row {
                match col {
                    Cell::Empty => print!(" - "),
                    Cell::P1 => print!(" x "),
                    Cell::P2 => print!(" o "),
                }
            }
            println!();
        }
    }

    fn select_cell(&self) -> (usize, usize) {
        loop {
            let mut row = String::new();
            let mut col = String::new();

            println!("Enter {:?} (row)  / (col) :", &self.turn);
            print!("row => ");
            io::stdout().flush().unwrap();
            io::stdin().read_line(&mut row).expect("Enter valid row");

            print!("column => ");
            io::stdout().flush().unwrap();
            io::stdin().read_line(&mut col).expect("Enter valid column");

            let row: usize = row.trim().parse().unwrap();
            let col: usize = col.trim().parse().unwrap();

            if row < ROW && col < COLUMN && self.board[row][col] == Cell::Empty {
                return (row, col);
            }
        }
    }
}

fn normalize(string_value: &mut String) {
    *string_value = string_value.trim().to_string()
}

fn check_board_full(game: &Game) -> bool {
    for row in game.board {
        for col in row {
            if col == Cell::Empty {
                return false;
            }
        }
    }

    return true;
}

fn check_victory(game: &Game) -> bool {
    //check diagonal
    if game.board[0][0] != Cell::Empty
        && game.board[0][0] == game.board[1][1]
        && game.board[1][1] == game.board[2][2]
    {
        return true;
    }

    if game.board[0][2] != Cell::Empty
        && game.board[0][2] == game.board[1][1]
        && game.board[1][1] == game.board[2][0]
    {
        return true;
    }

    for i in 0..ROW {
        if game.board[i][0] != Cell::Empty
            && game.board[i][0] == game.board[i][1]
            && game.board[i][1] == game.board[i][2]
        {
            return true;
        }
    }

    for j in 0..COLUMN {
        if game.board[0][j] != Cell::Empty
            && game.board[0][j] == game.board[1][j]
            && game.board[1][j] == game.board[2][j]
        {
            return true;
        }
    }

    return false;
}

fn main() {
    let mut game = Game {
        board: [[Cell::Empty; COLUMN]; ROW],
        mode: Mode::UNDEFINED,
        player1: String::new(),
        player2: String::new(),
        turn: PlayerTurn::P1,
    };

    game.init();

    println!("Player 1 : {} -- Player 2 : {}", game.player1, game.player2);

    game.print_board();

    let mut endgame = false;
    let mut victory = false;

    while !endgame {
        let (row, col) = game.select_cell();
        if game.turn == PlayerTurn::P1 {
            game.board[row][col] = Cell::P1;
        } else {
            game.board[row][col] = Cell::P2;
        }
        let _ = clearscreen::clear();
        game.print_board();
        victory = check_victory(&game);
        if victory {
            endgame = true;
        } else if check_board_full(&game) {
            println!("Draw !!");
            endgame = true;
        } else {
            game.turn = match game.turn {
                PlayerTurn::P1 => PlayerTurn::P2,
                PlayerTurn::P2 => PlayerTurn::P1,
            };
        }
    }

    game.print_board();
    if victory {
        let winner = match game.turn {
            PlayerTurn::P1 => &game.player1,
            PlayerTurn::P2 => &game.player2,
        };

        println!("{} win !!", winner);
    }
}
