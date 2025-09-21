use std::{collections::HashMap, fmt::Display};

#[derive(Clone)]
pub struct Response {
    pub status: u16,
    pub headers: HashMap<String, Vec<String>>,
    pub body: Vec<u8>,
}
impl Display for Response {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.status)
    }
}
impl Into<Vec<u8>> for Response {
    fn into(self) -> Vec<u8> {
        let mut buffer = vec![];
        buffer.extend_from_slice(b"HTTP/1.1 ");
        buffer.extend_from_slice(self.status.to_string().as_bytes());
        buffer.extend_from_slice(b" ");
        buffer.extend_from_slice(match self.status {
            100 => b"Continue",
            101 => b"Switching Protocols",
            102 => b"Processing",
            200 => b"OK",
            201 => b"Created",
            202 => b"Accepted",
            203 => b"Non Authoritative Information",
            204 => b"No Content",
            205 => b"Reset Content",
            206 => b"Partial Content",
            207 => b"Multi-Status",
            208 => b"Already Reported",
            226 => b"IM Used",
            300 => b"Multiple Choices",
            301 => b"Moved Permanently",
            302 => b"Found",
            303 => b"See Other",
            304 => b"Not Modified",
            305 => b"Use Proxy",
            307 => b"Temporary Redirect",
            308 => b"Permanent Redirect",
            400 => b"Bad Request",
            401 => b"Unauthorized",
            402 => b"Payment Required",
            403 => b"Forbidden",
            404 => b"Not Found",
            405 => b"Method Not Allowed",
            406 => b"Not Acceptable",
            407 => b"Proxy Authentication Required",
            408 => b"Request Timeout",
            409 => b"Conflict",
            410 => b"Gone",
            411 => b"Length Required",
            412 => b"Precondition Failed",
            413 => b"Payload Too Large",
            414 => b"URI Too Long",
            415 => b"Unsupported Media Type",
            416 => b"Range Not Satisfiable",
            417 => b"Expectation Failed",
            418 => b"I'm a teapot",
            421 => b"Misdirected Request",
            422 => b"Unprocessable Entity",
            423 => b"Locked",
            424 => b"Failed Dependency",
            425 => b"Too Early",
            426 => b"Upgrade Required",
            428 => b"Precondition Required",
            429 => b"Too Many Requests",
            431 => b"Request Header Fields Too Large",
            451 => b"Unavailable For Legal Reasons",
            500 => b"Internal Server Error",
            501 => b"Not Implemented",
            502 => b"Bad Gateway",
            503 => b"Service Unavailable",
            504 => b"Gateway Timeout",
            505 => b"HTTP Version Not Supported",
            506 => b"Variant Also Negotiates",
            507 => b"Insufficient Storage",
            508 => b"Loop Detected",
            510 => b"Not Extended",
            511 => b"Network Authentication Required",
            _ => b"Unknown",
        });
        buffer.extend_from_slice(b"\r\n");
        for (key, values) in self.headers {
            for value in values {
                buffer.extend_from_slice(key.as_bytes());
                buffer.extend_from_slice(b": ");
                buffer.extend_from_slice(value.as_bytes());
                buffer.extend_from_slice(b"\r\n");
            }
        }
        buffer.extend_from_slice(b"\r\n");
        buffer.extend_from_slice(&self.body);

        buffer
    }
}

#[derive(Clone)]
pub struct ResponseBuilder {
    status: u16,
    headers: HashMap<String, Vec<String>>,
}
impl ResponseBuilder {

    /// 新しい ResponseBuilder を作成します。
    pub fn new() -> ResponseBuilder {
        ResponseBuilder {
            status: 200,
            headers: HashMap::new(),
        }
    }

    /// ステータスコードを設定します。
    pub fn status(&mut self, status: u16) -> &mut ResponseBuilder {
        self.status = status;
        self
    }

    /// ヘッダーを設定します。
    pub fn header(&mut self, name: &str, value: &str) -> &mut ResponseBuilder {
        self.headers.entry(name.to_lowercase())
            .or_insert_with(|| vec![])
            .push(value.to_string());
        self
    }

    /// ResponseBuilder からレスポンスを生成します。
    pub fn build(&mut self, body: Vec<u8>) -> Response {
        self.header("content-length", &body.len().to_string());

        Response {
            status: self.status,
            headers: self.headers.clone(),
            body,
        }
    }

}
