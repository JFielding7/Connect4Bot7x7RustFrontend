use gloo_net::http::Request;
use serde::{Serialize, de::DeserializeOwned};


pub async fn post_request_empty(
    url: &str,
) -> Result<(), gloo_net::Error> {
    Ok(Request::post(url)
        .send()
        .await?
        .json()
        .await?)
}

pub async fn post_request_json<Req, Res>(
    url: &str,
    payload: Req,
) -> Result<Res, gloo_net::Error>
where
    Req: Serialize,
    Res: DeserializeOwned,
{
    Ok(Request::post(url)
        .json(&payload)?
        .send()
        .await?
        .json()
        .await?)
}


