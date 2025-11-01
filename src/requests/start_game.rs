use gloo_net::http::Request;
use serde::{Deserialize, Serialize};
use crate::requests::request::post_request_json;

#[derive(Serialize, Debug, Clone)]
pub struct StartGameRequest {
    pub(crate) player_first: bool
}

#[derive(Deserialize, Debug, Clone)]
pub struct StartGameResponse {
    com_first_move: Option<i32>,
}

pub async fn start_game(req: StartGameRequest) -> Result<StartGameResponse, gloo_net::Error> {
    const URL: &str = "https://7x7connect4bot.com/api/start_game";

    Ok(post_request_json(URL, req).await?)
}
