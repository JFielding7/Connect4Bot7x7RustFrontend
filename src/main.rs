use crate::app::App;

mod components;
mod app;
mod requests;
mod game;

fn main() {
    yew::Renderer::<App>::new().render();
}
