use super::definition::CapturedRequest;
use bytes::Bytes;
use http_body_util::BodyExt;
use hyper::Request;
use hyper::body::Incoming;

pub async fn collect_request(
    req: Request<Incoming>,
) -> Result<CapturedRequest, Box<dyn std::error::Error + Send + Sync>> {
    let method = req.method().to_string();
    let url = req.uri().to_string();

    let mut headers = Vec::new();
    for (name, value) in req.headers() {
        if let Ok(v_str) = value.to_str() {
            headers.push((name.as_str().to_string(), v_str.to_string()));
        }
    }

    let body_bytes = req.into_body().collect().await?.to_bytes();

    Ok(CapturedRequest {
        method,
        url,
        headers,
        body: body_bytes.to_vec(),
    })
}
