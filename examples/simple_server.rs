use std::net::TcpListener;

use kshttp::ResponseBuilder;

fn main() {
    let listener = TcpListener::bind("127.0.0.1:80").expect("Could not bind address");
    kshttp::HttpServer::new()
        .with_request_handler(|request| {
            Some(ResponseBuilder::new()
                .build(format!("{} {}", request.method, request.path).as_bytes().to_vec()))
        })
        .listen(&listener);
}
