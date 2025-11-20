use fastly::{Body, Error, Request, Response};
use fastly::experimental::{BodyExt, StreamingBodyExt};
use fastly::experimental::reusable_sessions::*;
use fastly::http::{header, HeaderName, HeaderValue, StatusCode, Version};

fn handle_request(req: Request, n: usize) {
    let msg = format!("test response body (loop #{n})");

    match req.get_path() {
        "/nostream" => {
            let mut body = Body::from(msg);
            body.append_trailer("grpc-status", "0");
            Response::from_status(StatusCode::OK)
                .with_version(Version::HTTP_2)
                .with_body(body)
                .send_to_client()
        }
        "/stream" => {
            let mut body = Body::from(msg);
            let mut body = Response::from_status(StatusCode::OK)
                .with_version(Version::HTTP_2)
                .with_body(body)
                .stream_to_client();
            body.append_trailer("grpc-status", "1");
            body.finish();
        }
        _ => {
            Response::from_status(StatusCode::NOT_FOUND)
                .with_body("use /stream or /nostream")
                .send_to_client()
        }
    }
}

fn main() {
    let mut req = Request::from_client();
    let mut n = 0;

    loop {
        let resp = handle_request(req, n);
        n += 1;

        let options = NextRequestOptions::default();
        let mut next = RequestPromise::new(&options).expect("can create promise");

        req = loop {
            match next.wait() {
                Ok(req) => break req,
                Err(NextRequestError::Timeout(again)) => next = again,
                Err(NextRequestError::EndOfSession) => return,
                Err(e) => panic!("unexpected error: {e}"),
            }
        }
    }
}
