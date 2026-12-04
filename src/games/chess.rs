// Piece codes are 4 bits so a 64-square board fits in 32 bytes.
const EMPTY: u8 = 0;
const WHITE_PAWN: u8 = 1;
const WHITE_ROOK: u8 = 2;
const WHITE_KNIGHT: u8 = 3;
const WHITE_BISHOP: u8 = 4;
const WHITE_QUEEN: u8 = 5;
const WHITE_KING: u8 = 6;
const BLACK_PAWN: u8 = 9;
const BLACK_ROOK: u8 = 10;
const BLACK_KNIGHT: u8 = 11;
const BLACK_BISHOP: u8 = 12;
const BLACK_QUEEN: u8 = 13;
const BLACK_KING: u8 = 14;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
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
    #[inline(always)]
    const fn from_u8(value: u8) -> Option<Self> {
        match value {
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
            _ => None,
        }
    }

    #[inline(always)]
    pub const fn is_white(self) -> bool {
        (self as u8) < 9
    }

    #[inline(always)]
    pub const fn kind(self) -> u8 {
        (self as u8) & 0b111
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Color {
    White,
    Black,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    WhiteWins,
    BlackWins,
    Draw,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    GameOver,
    WrongPlayer,
    SpotTaken,
    OutOfBounds,
    SimultaneousMove,
    EmptySpace,
    IllegalMove,
    InvalidPromotion,
    Unknown,
}

/// A compact 64-square chess representation.
#[derive(Clone, Copy)]
pub struct Game {
    field: [u8; 32],
    side_to_move: Color,
    castling: u8,
    en_passant: u8,
    halfmove: u8,
    state: u8,
}

impl Game {
    #[inline(always)]
    pub const fn new_game() -> Self {
        let mut game = Self {
            field: [0u8; 32],
            side_to_move: Color::White,
            castling: 0b1111,
            en_passant: u8::MAX,
            halfmove: 0,
            state: 0,
        };
        game.field = [0u8; 32];
        let white_back = [
            WHITE_ROOK,
            WHITE_KNIGHT,
            WHITE_BISHOP,
            WHITE_QUEEN,
            WHITE_KING,
            WHITE_BISHOP,
            WHITE_KNIGHT,
            WHITE_ROOK,
        ];
        let black_back = [
            BLACK_ROOK,
            BLACK_KNIGHT,
            BLACK_BISHOP,
            BLACK_QUEEN,
            BLACK_KING,
            BLACK_BISHOP,
            BLACK_KNIGHT,
            BLACK_ROOK,
        ];
        let mut x = 0;
        while x < 8 {
            game.set_code_raw(x, 0, white_back[x as usize]);
            game.set_code_raw(x, 1, WHITE_PAWN);
            game.set_code_raw(x, 6, BLACK_PAWN);
            game.set_code_raw(x, 7, black_back[x as usize]);
            x += 1;
        }
        game
    }

    #[inline(always)]
    const fn set_code_raw(&mut self, x: u8, y: u8, code: u8) {
        let pos = (y * 8 + x) as usize;
        let byte = pos / 2;
        if pos & 1 == 0 {
            self.field[byte] = (self.field[byte] & 0xf0) | code;
        } else {
            self.field[byte] = (self.field[byte] & 0x0f) | (code << 4);
        }
    }

    #[inline(always)]
    const fn code_at(&self, pos: u8) -> u8 {
        if pos >= 64 {
            return EMPTY;
        }
        if pos & 1 == 0 {
            self.field[pos as usize / 2] & 0xf
        } else {
            self.field[pos as usize / 2] >> 4
        }
    }

    #[inline(always)]
    pub const fn get_pos(&self, x: u8, y: u8) -> Option<Piece> {
        if x >= 8 || y >= 8 {
            return None;
        }
        Piece::from_u8(self.code_at(y * 8 + x))
    }

    pub fn get_board(&self) -> [[Option<Piece>; 8]; 8] {
        let mut board = [[const { None }; 8]; 8];
        let mut y = 0;
        while y < 8 {
            let mut x = 0;
            while x < 8 {
                board[y as usize][x as usize] = self.get_pos(x, y);
                x += 1;
            }
            y += 1;
        }
        board
    }

    #[inline(always)]
    pub const fn current_player(&self) -> Color {
        self.side_to_move
    }

    #[inline(always)]
    pub const fn game_over(&self) -> Option<Outcome> {
        match self.state {
            1 => Some(Outcome::WhiteWins),
            2 => Some(Outcome::BlackWins),
            3 => Some(Outcome::Draw),
            _ => None,
        }
    }

    fn set_piece(&mut self, pos: u8, piece: Option<Piece>) {
        let code = match piece {
            Some(value) => value as u8,
            None => EMPTY,
        };
        let byte = pos as usize / 2;
        if pos & 1 == 0 {
            self.field[byte] = (self.field[byte] & 0xf0) | code;
        } else {
            self.field[byte] = (self.field[byte] & 0x0f) | (code << 4);
        }
    }

    #[inline(always)]
    fn piece_at(&self, pos: u8) -> Option<Piece> {
        Piece::from_u8(self.code_at(pos))
    }

    fn is_attacked(&self, square: u8, by_white: bool) -> bool {
        let sx = (square & 7) as i16;
        let sy = (square / 8) as i16;

        let pawn = if by_white { WHITE_PAWN } else { BLACK_PAWN };
        let pawn_source_y = sy + if by_white { -1 } else { 1 };
        let mut dx = -1i16;
        while dx <= 1 {
            if dx != 0 {
                let px = sx + dx;
                if px >= 0 && px < 8 && pawn_source_y >= 0 && pawn_source_y < 8 {
                    if self.code_at((pawn_source_y * 8 + px) as u8) == pawn {
                        return true;
                    }
                }
            }
            dx += 2;
        }

        const KNIGHT_STEPS: [(i16, i16); 8] = [
            (-2, -1),
            (-2, 1),
            (-1, -2),
            (-1, 2),
            (1, -2),
            (1, 2),
            (2, -1),
            (2, 1),
        ];
        for (dx, dy) in KNIGHT_STEPS {
            let x = sx + dx;
            let y = sy + dy;
            if x >= 0 && x < 8 && y >= 0 && y < 8 {
                let code = self.code_at((y * 8 + x) as u8);
                if code == (if by_white { WHITE_KNIGHT } else { BLACK_KNIGHT }) {
                    return true;
                }
            }
        }

        const ORTHOGONAL: [(i16, i16); 4] = [(1, 0), (-1, 0), (0, 1), (0, -1)];
        for (dx, dy) in ORTHOGONAL {
            let mut x = sx + dx;
            let mut y = sy + dy;
            while x >= 0 && x < 8 && y >= 0 && y < 8 {
                let code = self.code_at((y * 8 + x) as u8);
                if code != EMPTY {
                    let rook = if by_white { WHITE_ROOK } else { BLACK_ROOK };
                    let queen = if by_white { WHITE_QUEEN } else { BLACK_QUEEN };
                    if code == rook || code == queen {
                        return true;
                    }
                    break;
                }
                x += dx;
                y += dy;
            }
        }

        const DIAGONAL: [(i16, i16); 4] = [(1, 1), (1, -1), (-1, 1), (-1, -1)];
        for (dx, dy) in DIAGONAL {
            let mut x = sx + dx;
            let mut y = sy + dy;
            while x >= 0 && x < 8 && y >= 0 && y < 8 {
                let code = self.code_at((y * 8 + x) as u8);
                if code != EMPTY {
                    let bishop = if by_white { WHITE_BISHOP } else { BLACK_BISHOP };
                    let queen = if by_white { WHITE_QUEEN } else { BLACK_QUEEN };
                    if code == bishop || code == queen {
                        return true;
                    }
                    break;
                }
                x += dx;
                y += dy;
            }
        }

        for (dx, dy) in [
            (-1i16, -1i16),
            (-1, 0),
            (-1, 1),
            (0, -1),
            (0, 1),
            (1, -1),
            (1, 0),
            (1, 1),
        ] {
            let x = sx + dx;
            let y = sy + dy;
            if x >= 0 && x < 8 && y >= 0 && y < 8 {
                let code = self.code_at((y * 8 + x) as u8);
                if code == (if by_white { WHITE_KING } else { BLACK_KING }) {
                    return true;
                }
            }
        }
        false
    }

    fn king_square(&self, white: bool) -> Option<u8> {
        let king = if white { WHITE_KING } else { BLACK_KING };
        let mut pos = 0u8;
        while pos < 64 {
            if self.code_at(pos) == king {
                return Some(pos);
            }
            pos += 1;
        }
        None
    }

    fn in_check(&self, white: bool) -> bool {
        match self.king_square(white) {
            Some(square) => self.is_attacked(square, !white),
            None => true,
        }
    }

    fn pseudo_legal(&self, from: u8, to: u8) -> bool {
        if from >= 64 || to >= 64 {
            return false;
        }
        let piece = match self.piece_at(from) {
            Some(piece) => piece,
            None => return false,
        };
        let white = piece.is_white();
        if let Some(destination) = self.piece_at(to) {
            if destination.is_white() == white {
                return false;
            }
        }

        let fx = (from & 7) as i16;
        let fy = (from / 8) as i16;
        let tx = (to & 7) as i16;
        let ty = (to / 8) as i16;
        let dx = tx - fx;
        let dy = ty - fy;

        match piece.kind() {
            1 => {
                let direction = if white { 1 } else { -1 };
                let start = if white { 1 } else { 6 };
                if dx == 0 && dy == direction && self.piece_at(to).is_none() {
                    return true;
                }
                if dx == 0
                    && dy == 2 * direction
                    && fy == start
                    && self.piece_at(to).is_none()
                    && self.piece_at(((fy + direction) * 8 + fx) as u8).is_none()
                {
                    return true;
                }
                if dx.abs() == 1 && dy == direction {
                    if self.piece_at(to).is_some() {
                        return true;
                    }
                    return to == self.en_passant;
                }
                false
            }
            2 => {
                if dx != 0 && dy != 0 {
                    return false;
                }
                self.clear_path(from, to)
            }
            3 => dx.abs() * dy.abs() == 2,
            4 => {
                if dx.abs() != dy.abs() {
                    return false;
                }
                self.clear_path(from, to)
            }
            5 => {
                if dx != 0 && dy != 0 && dx.abs() != dy.abs() {
                    return false;
                }
                self.clear_path(from, to)
            }
            6 => {
                if dx.abs() <= 1 && dy.abs() <= 1 {
                    return true;
                }
                if dy == 0 && dx.abs() == 2 {
                    return self.can_castle(from, to);
                }
                false
            }
            _ => false,
        }
    }

    fn clear_path(&self, from: u8, to: u8) -> bool {
        let fx = (from & 7) as i16;
        let fy = (from / 8) as i16;
        let tx = (to & 7) as i16;
        let ty = (to / 8) as i16;
        let sx = tx.cmp(&fx) as i16;
        let sy = ty.cmp(&fy) as i16;
        let mut x = fx + sx;
        let mut y = fy + sy;
        while x != tx || y != ty {
            if self.code_at((y * 8 + x) as u8) != EMPTY {
                return false;
            }
            x += sx;
            y += sy;
        }
        true
    }

    fn can_castle(&self, from: u8, to: u8) -> bool {
        let white = from < 8;
        let rank = if white { 0 } else { 7 };
        if from != rank * 8 + 4 {
            return false;
        }
        if self.in_check(white) {
            return false;
        }
        let kingside = to == rank * 8 + 6;
        let queenside = to == rank * 8 + 2;
        if !kingside && !queenside {
            return false;
        }
        let rights_ok = if white {
            if kingside {
                self.castling & 1 != 0
            } else {
                self.castling & 2 != 0
            }
        } else {
            if kingside {
                self.castling & 4 != 0
            } else {
                self.castling & 8 != 0
            }
        };
        if !rights_ok {
            return false;
        }
        if kingside {
            let rook = if white { WHITE_ROOK } else { BLACK_ROOK };
            if self.code_at(rank * 8 + 7) != rook
                || self.code_at(rank * 8 + 5) != EMPTY
                || self.code_at(rank * 8 + 6) != EMPTY
            {
                return false;
            }
            !self.is_attacked(rank * 8 + 5, !white) && !self.is_attacked(rank * 8 + 6, !white)
        } else {
            let rook = if white { WHITE_ROOK } else { BLACK_ROOK };
            if self.code_at(rank * 8) != rook
                || self.code_at(rank * 8 + 1) != EMPTY
                || self.code_at(rank * 8 + 2) != EMPTY
                || self.code_at(rank * 8 + 3) != EMPTY
            {
                return false;
            }
            !self.is_attacked(rank * 8 + 3, !white) && !self.is_attacked(rank * 8 + 2, !white)
        }
    }

    fn can_make_move(&self, from: u8, to: u8, promotion: Option<Piece>) -> bool {
        if !self.pseudo_legal(from, to) {
            return false;
        }
        let piece = match self.piece_at(from) {
            Some(piece) => piece,
            None => return false,
        };
        let to_y = to / 8;
        if piece.kind() == 1 && (to_y == 0 || to_y == 7) {
            match promotion {
                Some(value)
                    if value.is_white() == piece.is_white()
                        && matches!(value.kind(), 2 | 3 | 4 | 5) => {}
                _ => return false,
            }
        } else if promotion.is_some() {
            return false;
        }

        let mut copy = *self;
        copy.apply_move(from, to, promotion);
        !copy.in_check(piece.is_white())
    }

    fn apply_move(&mut self, from: u8, to: u8, promotion: Option<Piece>) {
        let piece = self.piece_at(from).unwrap();
        let captured = self.piece_at(to);

        if piece.kind() == 1
            && to == self.en_passant
            && captured.is_none()
            && ((from & 7) != (to & 7))
        {
            let captured_pos = if piece.is_white() { to - 8 } else { to + 8 };
            self.set_piece(captured_pos, None);
        }

        if piece.kind() == 6 {
            if piece.is_white() {
                self.castling &= !0b0011;
            } else {
                self.castling &= !0b1100;
            }
        }
        if piece.kind() == 2 {
            match from {
                0 => self.castling &= !0b0010,
                7 => self.castling &= !0b0001,
                56 => self.castling &= !0b1000,
                63 => self.castling &= !0b0100,
                _ => {}
            }
        }
        if let Some(captured_piece) = captured {
            if captured_piece.kind() == 2 {
                match to {
                    0 => self.castling &= !0b0010,
                    7 => self.castling &= !0b0001,
                    56 => self.castling &= !0b1000,
                    63 => self.castling &= !0b0100,
                    _ => {}
                }
            }
        }

        self.en_passant = u8::MAX;
        if piece.kind() == 1 && (to / 8).abs_diff(from / 8) == 2 {
            self.en_passant = (from + to) / 2;
        }

        self.set_piece(from, None);
        let placed = if piece.kind() == 1 && (to / 8 == 0 || to / 8 == 7) {
            promotion.unwrap_or(piece)
        } else {
            piece
        };
        self.set_piece(to, Some(placed));

        if piece.kind() == 6 && (to as i16 - from as i16).abs() == 2 {
            let rank = from / 8;
            if to % 8 == 6 {
                let rook = self.piece_at(rank * 8 + 7).unwrap();
                self.set_piece(rank * 8 + 7, None);
                self.set_piece(rank * 8 + 5, Some(rook));
            } else {
                let rook = self.piece_at(rank * 8).unwrap();
                self.set_piece(rank * 8, None);
                self.set_piece(rank * 8 + 3, Some(rook));
            }
        }

        if piece.kind() == 1 || captured.is_some() {
            self.halfmove = 0;
        } else if self.halfmove < 255 {
            self.halfmove += 1;
        }
        self.side_to_move = if piece.is_white() {
            Color::Black
        } else {
            Color::White
        };
    }

    fn has_legal_move(&self, white: bool) -> bool {
        let mut from = 0u8;
        while from < 64 {
            if let Some(piece) = self.piece_at(from) {
                if piece.is_white() == white {
                    let mut to = 0u8;
                    while to < 64 {
                        if piece.kind() == 1 && (to / 8 == 0 || to / 8 == 7) {
                            if self.can_make_move(
                                from,
                                to,
                                Some(if white {
                                    Piece::WhiteQueen
                                } else {
                                    Piece::BlackQueen
                                }),
                            ) {
                                return true;
                            }
                        } else if self.can_make_move(from, to, None) {
                            return true;
                        }
                        to += 1;
                    }
                }
            }
            from += 1;
        }
        false
    }

    pub fn play_move(
        &mut self,
        from: u8,
        to: u8,
        promotion: Option<Piece>,
    ) -> Result<&'static str, Error> {
        if self.state != 0 {
            return Err(Error::GameOver);
        }
        if from >= 64 || to >= 64 {
            return Err(Error::OutOfBounds);
        }
        let piece = match self.piece_at(from) {
            Some(piece) => piece,
            None => return Err(Error::EmptySpace),
        };
        let side_matches = (self.side_to_move == Color::White) == piece.is_white();
        if !side_matches {
            return Err(Error::WrongPlayer);
        }
        if let Some(destination) = self.piece_at(to) {
            if destination.is_white() == piece.is_white() {
                return Err(Error::SpotTaken);
            }
        }
        if !self.pseudo_legal(from, to) {
            return Err(Error::IllegalMove);
        }

        let y = to / 8;
        if piece.kind() == 1 && (y == 0 || y == 7) {
            match promotion {
                Some(value)
                    if value.is_white() == piece.is_white()
                        && matches!(value.kind(), 2 | 3 | 4 | 5) => {}
                _ => return Err(Error::InvalidPromotion),
            }
        } else if promotion.is_some() {
            return Err(Error::InvalidPromotion);
        }

        let mut copy = *self;
        copy.apply_move(from, to, promotion);
        if copy.in_check(piece.is_white()) {
            return Err(Error::IllegalMove);
        }
        *self = copy;

        let next_white = self.side_to_move == Color::White;
        if self.halfmove >= 100 {
            self.state = 3;
        } else if self.in_check(next_white) {
            if !self.has_legal_move(next_white) {
                self.state = if next_white { 2 } else { 1 };
            }
        } else if !self.has_legal_move(next_white) {
            self.state = 3;
        }

        Ok("Move played")
    }

    pub fn play_move_xy(
        &mut self,
        from_x: u8,
        from_y: u8,
        to_x: u8,
        to_y: u8,
        promotion: Option<Piece>,
    ) -> Result<&'static str, Error> {
        if from_x >= 8 || from_y >= 8 || to_x >= 8 || to_y >= 8 {
            return Err(Error::OutOfBounds);
        }
        self.play_move(from_y * 8 + from_x, to_y * 8 + to_x, promotion)
    }
}
