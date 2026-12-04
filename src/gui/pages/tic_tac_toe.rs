use dioxus::prelude::*;

use jj_lib::games::tic_tac_toe::{Game, Player};

pub fn TicTacToeGame() -> Element {
    let mut game = use_signal(|| Game::new_game(true));
    let mut result = use_signal(|| None::<Player>);

    rsx! {
        div { class: "ttt-card",
            div { class: "ttt-heading",
                h2 { "Tic-Tac-Toe" }
                button {
                    class: "secondary-button",
                    onclick: move |_| {
                        game.set(Game::new_game(true));
                        result.set(None);
                    },
                    "New game"
                }
            }
            if let Some(winner) = *result.read() {
                p { class: "game-status",
                    match winner {
                        Player::X => "X wins",
                        Player::O => "O wins",
                        Player::Both => "Draw",
                    }
                }
            } else {
                p { class: "game-status",
                    match game.read().current_player() {
                        Player::X => "X's turn",
                        Player::O => "O's turn",
                        Player::Both => "Game over",
                    }
                }
            }
            div { class: "ttt-board",
                for y in 0..3 {
                    for x in 0..3 {
                        {
                            let board = game.read().get_board();
                            rsx! {
                                button {
                                    class: "ttt-cell",
                                    disabled: result.read().is_some(),
                                    onclick: move |_| {
                                        let player = game.read().current_player();
                                        if game.write().play_move(x, y, player).is_none() {
                                            result.set(game.read().game_over());
                                        }
                                    },
                                    match board[y as usize * 3 + x as usize] {
                                        Some(Player::X) => "X",
                                        Some(Player::O) => "O",
                                        Some(Player::Both) | None => "",
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
