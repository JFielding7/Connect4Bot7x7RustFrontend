use yew::prelude::*;
use crate::components::cell::Cell;
use gloo::console::log;
use crate::game::game_board::{CellType, GameBoard, ROWS};

#[derive(Properties, PartialEq)]
pub struct ColProps {
    pub col_idx: usize,
    pub cells: [CellType; ROWS],
    pub game: UseStateHandle<GameBoard>,
}

#[function_component(Col)]
pub fn col(props: &ColProps) -> Html {
    let col_idx = props.col_idx;

    let make_move = {
        let game = props.game.clone();
        let move_history = props.game.move_history.clone();

        Callback::from(move |_| {
            let mut new_game = (*game).clone();
            let made_move = new_game.play_move(col_idx);
            
            if made_move {
                game.set(new_game);
            }
        })
    };

    let onmouseover = {
        let game = props.game.clone();

        Callback::from(move |_| {
            let mut new_game = (*game).clone();
            new_game.set_hover(col_idx);
            game.set(new_game);
        })
    };

    let onmouseleave = {
        let game = props.game.clone();

        Callback::from(move |_| {
            let mut new_game = (*game).clone();
            new_game.clear_hover(col_idx);
            game.set(new_game);
        })
    };

    html! {
        <div {onmouseover} {onmouseleave} class="col" onclick={make_move}>
            { for props.cells.iter().rev().map(|&color| html! { <Cell cell={color} /> }) }
        </div>
    }
}
