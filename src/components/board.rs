use crate::components::col::Col;
use yew::prelude::*;
use crate::game::game_board::GameBoard;

#[derive(Properties, PartialEq)]
pub struct BoardProps {
    pub game: UseStateHandle<GameBoard>,
}

#[function_component(Board)]
pub fn board(props: &BoardProps) -> Html {
    html! {
        <div class="board">
            { for props.game.grid
                .into_iter()
                .enumerate()
                .map(|(i, col)| html! { 
                    <Col 
                        col_idx={i} 
                        cells={col} 
                        game={props.game.clone()}
                    /> 
                } ) 
            }
        </div>
    }
}
