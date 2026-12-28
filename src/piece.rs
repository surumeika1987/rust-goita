/// A piece type used by the game.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Piece {
    /// King (王)
    King,
    /// Rook (飛)
    Rook,
    /// Bishop (角)
    Bishop,
    /// Gold General (金)
    Gold,
    /// Silver General (銀)
    Silver,
    /// Knight (馬)
    Knight,
    /// Lance (香)
    Lance,
    /// Shi (し)
    Shi,
}

impl Piece {
    /// Returns the point value used for scoring.
    pub fn point_value(&self) -> u8 {
        match self {
            Piece::King => 50,
            Piece::Rook => 40,
            Piece::Bishop => 40,
            Piece::Gold => 30,
            Piece::Silver => 30,
            Piece::Knight => 20,
            Piece::Lance => 20,
            Piece::Shi => 10,
        }
    }
}

/// Default piece distribution used to initialize a game.
///
/// Each tuple represents `(Piece, count)`; the set contains 32 pieces.
pub const DEFAULT_PIECES: [(Piece, u8); 8] = [
    (Piece::King, 2),
    (Piece::Rook, 2),
    (Piece::Bishop, 2),
    (Piece::Gold, 4),
    (Piece::Silver, 4),
    (Piece::Knight, 4),
    (Piece::Lance, 4),
    (Piece::Shi, 10),
];
