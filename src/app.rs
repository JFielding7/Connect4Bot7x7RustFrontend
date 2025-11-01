use crate::components::move_history::MoveHistory;
use crate::components::start_button::StartButton;
use patternfly_yew::prelude::*;
use yew::prelude::*;
use crate::components::board::Board;
use crate::game::game_board::GameBoard;

#[function_component(App)]
pub fn app() -> Html {
    let game = use_state(|| GameBoard::empty());

    html! {
        <div class="app-container">
            <div class="center">
                <div class="header">
                    <div class="title-wrapper">
                        <Title size={Size::XXXXLarge}>{"Connect 4"}</Title>
                    </div>
                </div>

                <div class="game-wrapper">
                    <div class="board-center-wrapper">
                        <Board game={game.clone()} />
                        <MoveHistory game={game.clone()} />
                    </div>
                </div>

                <div class="button-container">
                    <StartButton game={game.clone()} player_first={true} text={"Go First"} />
                    <StartButton {game} player_first={false} text={"Go Second"} />
                </div>
            </div>
        </div>
    }
}
