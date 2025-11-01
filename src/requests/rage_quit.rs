use crate::requests::request::post_request_empty;

pub async fn rage_quit() -> Result<(), gloo_net::Error> {
    const URL: &str = "https://7x7connect4bot.com/api/rage_quit";

    Ok(post_request_empty(URL).await?)
}
