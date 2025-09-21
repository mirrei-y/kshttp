# kshttp

シンプルな HTTP/1.1 サーバー実装です。

```rust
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
```

`time` クレートを省略し、依存関係を `std` のみにすることもできます。
省略した場合、`Date` ヘッダーは追加されません。

## TODO

- レスポンスをデシリアライズした際、強制的にコネクションを閉じる (Nginx の 444 相当) ようにするオプションを追加する
