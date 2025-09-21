#![feature(string_from_utf8_lossy_owned)]

mod models;
mod deserializer;

use std::{io::Write, net::{SocketAddr, TcpListener, TcpStream}, sync::Arc, thread};

pub use models::{Method, Request, Response};
pub use crate::{deserializer::{parse_request, RequestError}, models::ResponseBuilder};

#[derive(Clone)]
pub struct HttpServer {
    bufsize: usize,
    request_handler: Option<Arc<dyn Fn(Request) -> Option<Response> + std::marker::Sync + std::marker::Send>>,
    error_handler: Option<Arc<dyn Fn(RequestError) -> Response + std::marker::Sync + std::marker::Send>>,
}

impl HttpServer {
    /// HttpServer を作成します。
    pub fn new() -> HttpServer {
        HttpServer {
            bufsize: 16384,
            request_handler: None,
            error_handler: None,
        }
    }

    /// 新しいコネクションを処理します。
    fn on_connection(&self, stream: &mut TcpStream, addr: SocketAddr) -> Response {
        match parse_request(stream, self.bufsize, &addr) {
            Ok(request) => {
                let date = {
                    #[cfg(feature = "date")] {
                        let now = time::UtcDateTime::now();
                        let day_name = &now.weekday().to_string()[0..3];
                        let month_name = &now.month().to_string()[0..3];
                        Some(format!("{}, {:0>2} {} {} {:0>2}:{:0>2}:{:0>2} GMT", day_name, now.day(), month_name, now.year(), now.hour(), now.minute(), now.second()))
                    }
                    #[cfg(not(feature = "date"))] {
                        None
                    }
                };

                let mut response = if let Some(response) = self.request_handler.as_ref().and_then(|h| h(request)) {
                    response
                } else {
                    ResponseBuilder::new()
                        .status(400)
                        .header("content-length", "0")
                        .build(vec![])
                };

                if let Some(date) = date {
                    response.headers.entry("date".to_string())
                        .or_insert_with(|| vec![])
                        .push(date);
                }

                response
            },
            Err(error) => {
                if let Some(error_handler) = &self.error_handler {
                    error_handler(error)
                } else {
                    ResponseBuilder::new()
                        .status(400)
                        .build(vec![])
                }
            },
        }
    }

    /// バッファサイズを設定します。
    pub fn with_buffer_size(&mut self, bufsize: usize) -> &mut Self {
        self.bufsize = bufsize;
        self
    }

    /// リクエストハンドラーを設定します。
    pub fn with_request_handler(&mut self, handler: impl Fn(Request) -> Option<Response> + std::marker::Sync + std::marker::Send + 'static) -> &mut Self {
        self.request_handler = Some(Arc::new(handler));
        self
    }

    /// エラーハンドラーを設定します。
    pub fn with_error_handler(&mut self, handler: impl Fn(RequestError) -> Response + std::marker::Sync + std::marker::Send + 'static) -> &mut Self {
        self.error_handler = Some(Arc::new(handler));
        self
    }

    /// TcpListener を使用して、サーバーを開始します。
    pub fn listen(&self, listener: &TcpListener) -> ! {
        loop {
            if let Ok((mut stream, addr)) = listener.accept() {
                let server = self.clone();
                thread::spawn(move || {
                    let response = server.on_connection(&mut stream, addr);
                    let _ = stream.write(&Into::<Vec<_>>::into(response));
                });
            }
        }
    }
}
