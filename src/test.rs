#[test]
fn tic_tac_toe() {
    use jj_lib::games::tic_tac_toe::{Error, Game, Player};

    let mut game = Game::new_game(true);

    assert_eq!(
        game.play_move(0, 0, Player::Both),
        Some(Error::SimultaneousMove)
    );
    assert_eq!(game.play_move(3, 0, Player::X), Some(Error::OutOfBounds));
    assert_eq!(game.play_move(0, 3, Player::X), Some(Error::OutOfBounds));
    assert_eq!(game.play_move(1, 1, Player::O), Some(Error::WrongPlayer));
    assert_eq!(game.play_move(1, 1, Player::X), None);
    assert_eq!(game.play_move(1, 1, Player::O), Some(Error::SpotTaken));
    assert_eq!(game.play_move(0, 0, Player::O), None);
    assert_eq!(game.play_move(0, 1, Player::X), None);
    assert_eq!(game.play_move(1, 0, Player::O), None);
    assert_eq!(game.play_move(2, 1, Player::X), None);
    assert_eq!(game.play_move(2, 0, Player::O), Some(Error::GameOver));
    assert_eq!(
        game.get_board(),
        [
            Some(Player::O),
            Some(Player::O),
            None,
            Some(Player::X),
            Some(Player::X),
            Some(Player::X),
            None,
            None,
            None
        ]
    )
}
