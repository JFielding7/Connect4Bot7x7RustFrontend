use yew::prelude::*;
use yew::props;
use crate::game::game_board::GameBoard;

#[derive(Properties, PartialEq)]
pub struct MoveHistoryProps {
    pub game: UseStateHandle<GameBoard>,
}

#[function_component(MoveHistory)]
pub fn move_history(props: &MoveHistoryProps) -> Html {
    if props.game.move_history.is_empty() {
        html! {}
    } else {
        html! {
            <div class="move-history-container">
                <h3>{"Moves"}</h3>
                    {for props.game.get_turn_history().iter().enumerate().map(|(i, col)| {
                        html_nested! {
                            <>
                                <div class="move-history-item">
                                    <span class="move-number">{format!("{i}.")}</span>
                                    <span class={"move-history-red-piece"}/>
                                    <span class={"move-history-col"}>{format!("→ {}", col.first_player_move)}</span>
                                    { if let Some(second_move) = col.second_player_move {
                                        html! {
                                            <>
                                                <span class={"move-history-yellow-piece"} />
                                                <span class={"move-history-col"}>{format!("→ {}", second_move)}</span>
                                            </>
                                        }
                                    } else {
                                        html! {}
                                    }}
                                </div>
                            </>
                        }
                    })}
            </div>
        }
    }
}
