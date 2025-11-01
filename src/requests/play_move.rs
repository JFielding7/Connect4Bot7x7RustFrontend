use crate::requests::request::post_request_json;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Debug, Clone)]
pub struct MoveRequest {
    col: i32,
}

#[derive(Deserialize, Debug, Clone)]
pub struct MoveResponse {
    com_move: i32,
    com_wins: bool,
}

pub async fn play_move(req: &MoveRequest) -> Result<MoveResponse, gloo_net::Error> {
    const URL: &str = "https://7x7connect4bot.com/api/play_move";
    
    Ok(post_request_json(URL, req).await?)
}
