use std::io::Error;

pub enum RequestError {
    /// パケットを HTTP リクエストとして処理できなかった
    ProtocolViolation,
    /// ソケットにエラーが発生した
    SocketError(Error),

    /// 不明なリクエストメソッド
    UnknownMethod,
}
