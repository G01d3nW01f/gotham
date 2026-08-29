use super::definition::{CapturedRequest, TargetLanguage};
use super::output::write_to_file;
use super::request_build::build_code;
use super::request_collect::collect_request;
use bytes::Bytes;
use http_body_util::Full;
use hyper::body::Incoming;
use hyper::{Request, Response, StatusCode};

pub async fn handle_intercept(
    req: Request<Incoming>,
    target: TargetLanguage,
    output_path: String,
) -> Result<Response<Full<Bytes>>, hyper::Error> {
    match collect_request(req).await {
        Ok(captured) => {
            let code = build_code(&captured, &target);
            println!("[+] Intercepted: {} {}", captured.method, captured.url);

            if let Err(e) = write_to_file(&output_path, &code) {
                eprintln!("[-] Output File Error: {}", e);
            }

            Ok(Response::new(Full::new(Bytes::from(
                "Request Intercepted and Generated Successfully.",
            ))))
        }
        Err(_) => {
            let mut res = Response::new(Full::new(Bytes::from("Failed to capture request")));
            *res.status_mut() = StatusCode::BAD_REQUEST;
            Ok(res)
        }
    }
}
