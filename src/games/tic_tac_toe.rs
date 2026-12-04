/// A representation of a Tic Tac Toe game.
pub struct Game {
    /// Bit # on field:
    ///
    /// 0 1 2<br/>
    /// 3 4 5<br/>
    /// 6 7 8
    ///
    /// Bits 9 - 17:
    /// - 0 - O
    /// - 1 - X
    ///
    /// Bit 18:
    /// - 0 - O's turn
    /// - 1 - X's turn
    ///
    /// Bits 30 - 31:
    /// - 00 - Game in progress
    /// - 01 - X wins
    /// - 10 - O wins
    /// - 11 - Draw
    field: u32,
}

const WINS: [u16; 8] = [
    0b111000000, // top row
    0b000111000, // midle row
    0b000000111, // bottom row
    0b100100100, // left column
    0b010010010, // middle column
    0b001001001, // right column
    0b001010100, // +diagonal
    0b100010001, // -diagonal
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Player {
    O,
    X,
    Both,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    GameOver,
    WrongPlayer,
    SpotTaken,
    OutOfBounds,
    SimultaneousMove,

    Unknown,
}

impl Game {
    /// Initializes a new game.
    #[inline(always)]
    pub const fn new_game(x_starts: bool) -> Self {
        Self {
            field: if x_starts { 1 << 18 } else { 0 },
        }
    }

    /// Starts a new game with the requested starting player.
    #[inline(always)]
    pub fn reset(&mut self, x_starts: bool) {
        self.field = if x_starts { 1 << 18 } else { 0 };
    }

    /// Returns the player whose turn it is.
    #[inline(always)]
    pub const fn current_player(&self) -> Player {
        if self.field & (1 << 18) != 0 {
            Player::X
        } else {
            Player::O
        }
    }

    /// Get board information.
    pub fn get_board(&self) -> [Option<Player>; 9] {
        let mut r = [const { None }; 9];

        for i in 0..9 {
            r[i] = if self.field & (1 << i) != 0 {
                Some(if self.field & (1 << (i + 9)) != 0 {
                    Player::X
                } else {
                    Player::O
                })
            } else {
                None
            };
        }

        r
    }

    /// Returns None if game is in progress.
    ///
    /// If game is over, the first bool value is true if X is the winner, the second true for O, and if the game ends in a draw, both values are true.
    #[inline(always)]
    pub const fn game_over(&self) -> Option<Player> {
        if self.field >> 30 != 0b00 {
            match self.field >> 30 {
                0b01 => Some(Player::X),
                0b10 => Some(Player::O),
                0b11 => Some(Player::Both),
                _ => panic!(
                    "A Tic Tac Toe game has reached what was supposed to be unreachable code.  If this continues to be an issue, please reach out to JJ."
                ),
            }
        } else {
            None
        }
    }

    /// Returns an error if move is illegal.
    ///
    /// x starts at 0 from left to right; y starts at 0 from top to bottom.
    pub fn play_move(&mut self, x: u8, y: u8, p: Player) -> Option<Error> {
        if self.game_over().is_some() {
            return Some(Error::GameOver);
        } else if x > 2 || y > 2 {
            return Some(Error::OutOfBounds);
        } else if p == Player::Both {
            return Some(Error::SimultaneousMove);
        } else if ((self.field >> 18) & 1 != 0 && p == Player::O)
            || ((self.field >> 18) & 1 == 0 && p == Player::X)
        {
            return Some(Error::WrongPlayer);
        }
        let pos = y * 3 + x;
        if self.field & (1 << pos) == 0 {
            self.field |= 1 << pos;
            if p == Player::X {
                self.field |= 1 << (pos + 9);
            }
            if let Some(r) = self.check_win() {
                match r {
                    (true, false) => self.field |= 0b01 << 30,
                    (false, true) => self.field |= 0b10 << 30,
                    (true, true) => self.field |= 0b11 << 30,
                    _ => unreachable!(
                        "A Tic Tac Toe game has reached what was supposed to be unreachable code.  If this continues to be an issue, please reach out to JJ."
                    ),
                }
            } else {
                self.field ^= 1 << 18;
            }
            None
        } else {
            Some(Error::SpotTaken)
        }
    }

    #[inline(always)]
    const fn mask_pos_x(&self) -> u16 {
        ((self.field & 0b111111111) & (self.field >> 9)) as u16
    }
    #[inline(always)]
    const fn mask_pos_o(&self) -> u16 {
        ((self.field & 0b111111111) & (!self.field >> 9)) as u16
    }
    fn check_win(&self) -> Option<(bool, bool)> {
        for win in WINS {
            if self.mask_pos_x() & win == win {
                return Some((true, false));
            } else if self.mask_pos_o() & win == win {
                return Some((false, true));
            }
        }
        if self.field & 0b111111111 == 0b111111111 {
            Some((true, true))
        } else {
            None
        }
    }
}
