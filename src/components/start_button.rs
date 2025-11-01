use gloo::console::log;
use patternfly_yew::prelude::{Button, ButtonVariant};
use wasm_bindgen_futures::spawn_local;
use yew::{function_component, html, props, Callback, Html, Properties, UseStateHandle};
use crate::game::game_board::GameBoard;
use crate::requests::start_game::{start_game, StartGameRequest};

#[derive(Properties, PartialEq)]
pub struct StartButtonProps {
    pub game: UseStateHandle<GameBoard>,
    pub player_first: bool,
    pub text: String,
}

#[function_component(StartButton)]
pub fn start_button(props: &StartButtonProps) -> Html {
    let first = props.player_first;

    let onclick = {
        let game = props.game.clone();

        Callback::from(move |_| {
            // let request = StartGameRequest {
            //     player_first: first,
            // };
            //
            // spawn_local(async move {
            //     match start_game(request).await {
            //         Ok(response) => {
            //
            //         }
            //         Err(err) => {
            //             web_sys::console::error_1(&format!("Error: {:?}", err).into());
            //         }
            //     }
            // });

            log!(format!("Clicked {}", first));
            game.set(GameBoard::new_game(first));
        })
    };

    html! {
        <Button
            variant={ButtonVariant::Primary}
            class="start-button"
            onclick={onclick}
        >
            {props.text.clone()}
        </Button>
    }
}
