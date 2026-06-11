// 0b000 - empty
// 0b001 - pawn
// 0b010 - rook
// 0b011 - knight
// 0b100 - bishop
// 0b101 - queen
// 0b110 - king
// 0b111 - RESERVED

const EMPTY: u8 = 0b000;
const PAWN: u8 = 0b001;
const ROOK: u8 = 0b010;
const KNIGHT: u8 = 0b011;
const BISHOP: u8 = 0b100;
const QUEEN: u8 = 0b101;
const KING: u8 = 0b110;

#[derive(Clone, Copy)]
pub enum Piece {
    Pawn,
    Rook,
    Knight,
    Bishop,
    Queen,
    King,
}
impl Piece {
    fn from_u8(n: u8) -> Option<Self> {
        match n {
            EMPTY => None,
            PAWN => Some(Self::Pawn),
            ROOK => Some(Self::Rook),
            KNIGHT => Some(Self::Knight),
            BISHOP => Some(Self::Bishop),
            QUEEN => Some(Self::Queen),
            KING => Some(Self::King),
            _ => unreachable!(
                "A Chess game has reached what was supposed to be unreachable code.  If this continues to be an issue, please reach out to JJ."
            ),
        }
    }
}

#[derive(Debug, PartialEq)]
pub enum Error {
    GameOver,
    WrongPlayer,
    SpotTaken,
    OutOfBounds,
    SimultaneousMove,

    Unknown,
}

/// A representation of a Chess game.
pub struct Game {
    field: [u32; 8],
}
impl Game {
    //fn get_pos(&self, x: u8, y: u8) -> Option<Piece> {
    //    if x == 0 && y == 0 {}
    //    let pos = y * 8 + x;
    //}
    //pub fn get_board(&self) -> [[Option<Piece>; 8]; 8] {
    //    let mut r: [[Option<Piece>; 8]; 8] = [[const { None }; 8]; 8];
    //}
}
