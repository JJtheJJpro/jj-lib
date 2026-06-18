// 0b000 - empty
// 0b001 - pawn
// 0b010 - rook
// 0b011 - knight
// 0b100 - bishop
// 0b101 - queen
// 0b110 - king
// 0b111 - RESERVED

const EMPTY: u8 = 0b0000;

const WHITE_PAWN: u8 = 0b0001;
const WHITE_ROOK: u8 = 0b0010;
const WHITE_KNIGHT: u8 = 0b0011;
const WHITE_BISHOP: u8 = 0b0100;
const WHITE_QUEEN: u8 = 0b0101;
const WHITE_KING: u8 = 0b0110;

const BLACK_PAWN: u8 = 0b1001;
const BLACK_ROOK: u8 = 0b1010;
const BLACK_KNIGHT: u8 = 0b1011;
const BLACK_BISHOP: u8 = 0b1100;
const BLACK_QUEEN: u8 = 0b1101;
const BLACK_KING: u8 = 0b1110;

#[derive(Clone, Copy)]
#[repr(u8)]
pub enum Piece {
    WhitePawn = 1,
    WhiteRook,
    WhiteKnight,
    WhiteBishop,
    WhiteQueen,
    WhiteKing,

    BlackPawn = 9,
    BlackRook,
    BlackKnight,
    BlackBishop,
    BlackQueen,
    BlackKing,
}
impl Piece {
    const fn from_u8(n: u8) -> Option<Self> {
        match n {
            EMPTY => None,

            WHITE_PAWN => Some(Self::WhitePawn),
            WHITE_ROOK => Some(Self::WhiteRook),
            WHITE_KNIGHT => Some(Self::WhiteKnight),
            WHITE_BISHOP => Some(Self::WhiteBishop),
            WHITE_QUEEN => Some(Self::WhiteQueen),
            WHITE_KING => Some(Self::WhiteKing),

            BLACK_PAWN => Some(Self::BlackPawn),
            BLACK_ROOK => Some(Self::BlackRook),
            BLACK_KNIGHT => Some(Self::BlackKnight),
            BLACK_BISHOP => Some(Self::BlackBishop),
            BLACK_QUEEN => Some(Self::BlackQueen),
            BLACK_KING => Some(Self::BlackKing),

            _ => panic!(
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

macro_rules! combine {
    ($p1:expr, $p2:expr) => {
        $p1 | ($p2 << 4)
    };
}

/// A representation of a Chess game.
pub struct Game {
    field: [u8; 32],
}
impl Game {
    #[inline(always)]
    pub const fn new_game() -> Self {
        Self {
            field: [
                // r1
                combine!(WHITE_ROOK, WHITE_KNIGHT),
                combine!(WHITE_BISHOP, WHITE_QUEEN),
                combine!(WHITE_KING, WHITE_BISHOP),
                combine!(WHITE_KNIGHT, WHITE_ROOK),
                // r2
                combine!(WHITE_PAWN, WHITE_PAWN),
                combine!(WHITE_PAWN, WHITE_PAWN),
                combine!(WHITE_PAWN, WHITE_PAWN),
                combine!(WHITE_PAWN, WHITE_PAWN),
                // r3
                combine!(EMPTY, EMPTY),
                combine!(EMPTY, EMPTY),
                combine!(EMPTY, EMPTY),
                combine!(EMPTY, EMPTY),
                // r4
                combine!(EMPTY, EMPTY),
                combine!(EMPTY, EMPTY),
                combine!(EMPTY, EMPTY),
                combine!(EMPTY, EMPTY),
                // r5
                combine!(EMPTY, EMPTY),
                combine!(EMPTY, EMPTY),
                combine!(EMPTY, EMPTY),
                combine!(EMPTY, EMPTY),
                // r6
                combine!(EMPTY, EMPTY),
                combine!(EMPTY, EMPTY),
                combine!(EMPTY, EMPTY),
                combine!(EMPTY, EMPTY),
                // r7
                combine!(BLACK_PAWN, BLACK_PAWN),
                combine!(BLACK_PAWN, BLACK_PAWN),
                combine!(BLACK_PAWN, BLACK_PAWN),
                combine!(BLACK_PAWN, BLACK_PAWN),
                // r8
                combine!(BLACK_ROOK, BLACK_KNIGHT),
                combine!(BLACK_BISHOP, BLACK_QUEEN),
                combine!(BLACK_KING, BLACK_BISHOP),
                combine!(BLACK_KNIGHT, BLACK_ROOK),
            ],
        }
    }

    #[inline(always)]
    const fn get_pos(&self, x: u8, y: u8) -> Option<Piece> {
        let pos = y * 8 + x;
        let v = if pos % 2 != 0 {
            self.field[pos as usize / 2] & 0b1111
        } else {
            self.field[pos as usize / 2] >> 4
        };
        Piece::from_u8(v)
    }
    pub fn get_board(&self) -> [[Option<Piece>; 8]; 8] {
        let mut r: [[Option<Piece>; 8]; 8] = [[const { None }; 8]; 8];

        for y in 0..8 {
            for x in 0..8 {
                r[y as usize][x as usize] = self.get_pos(x, y);
            }
        }

        r
    }
}
