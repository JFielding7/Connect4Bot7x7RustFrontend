use yew::prelude::*;
use crate::game::game_board::CellType;

#[derive(Properties, PartialEq)]
pub struct CellProps {
    pub cell: CellType,
}

#[function_component(Cell)]
pub fn cell(props: &CellProps) -> Html {
    html! {
        <div class={format!("cell {}", props.cell.class_name())}>
            <div class="cell-hover"></div>
        </div>
    }
}
