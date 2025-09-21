use std::{collections::HashMap, fmt::Display, net::SocketAddr};

use crate::Method;

pub struct Request {
    pub method: Method,
    pub path: String,
    pub headers: HashMap<String, Vec<String>>,
    pub ip: SocketAddr,
}

impl Display for Request {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} {}{}", self.method, self.path, if self.headers.len() > 0 {
            format!(" (with {} headers)", self.headers.len())
        } else {
            "".to_string()
        })
    }
}
