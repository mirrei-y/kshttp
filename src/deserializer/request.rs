use std::{collections::HashMap, io::Read, net::SocketAddr};

use crate::{deserializer::error::RequestError, Method, Request};

/// 指定されたバッファとカーソルから、次に指定されたバイト数を読み込めるようにストリームから追記します。
fn append_from_stream(buffer: &mut Vec<u8>, stream: &mut impl Read, cursor: usize, bytes: usize, bufsize: usize) -> Result<(), RequestError> {
    if buffer.len().checked_sub(cursor + bytes).is_none() {
        let mut sub_buf = vec![0; bufsize];
        let read = stream.read(&mut sub_buf).map_err(|e| RequestError::SocketError(e))?;
        if read < bytes {
            return Err(RequestError::ProtocolViolation);
        }
        buffer.append(&mut sub_buf[0..read].to_vec());
    }

    Ok(())
}

/// リクエストをパースします。
pub fn parse_request(stream: &mut impl Read, bufsize: usize, addr: &SocketAddr) -> Result<Request, RequestError> {
    // TODO: タイムアウト
    let mut cursor = 0;
    let mut buf = vec![];

    /// カーソルから先、指定されたバイト数が読み込み可能になるように調整します。
    macro_rules! append {
        ($bytes: literal) => {
            append_from_stream(&mut buf, stream, cursor, $bytes, bufsize)?
        };
    }
    /// 指定された expression: expr が true の間、スキップします。
    /// スキップされたバイト列は、スライスとして戻り値になります。
    macro_rules! skip {
        ($expression: expr) => {{
            let start_at = cursor;

            append!(1);
            while $expression {
                cursor += 1;
                append!(1);
            }

            &buf[start_at..cursor]
        }};
    }
    /// 改行が来るまでスキップします。
    /// このマクロは CR + LF を考慮します。
    macro_rules! skip_until_break {
        () => {{
            let start_at = cursor;
            let result = skip!(buf[cursor] != b'\r' && buf[cursor] != b'\n');

            if buf[cursor] == b'\r' {
                let carriage_pos = cursor;
                skip!(buf[cursor] != b'\n');

                &buf[start_at..={
                    if cursor - 1 == carriage_pos {
                        cursor - 2
                    } else {
                        cursor - 1
                    }
                }]
            } else {
                result
            }
        }};
    }

    let method = TryInto::<Method>::try_into(skip!(buf[cursor] != b' ')).map_err(|_| RequestError::UnknownMethod)?;
    cursor += 1;

    let path = String::from_utf8_lossy_owned(skip!(buf[cursor] != b' ').to_vec());
    cursor += 1;

    let protocol = String::from_utf8_lossy_owned(skip_until_break!().to_vec());
    cursor += 1;

    let mut headers = HashMap::<String, Vec<String>>::new();
    loop {
        let header_name = String::from_utf8_lossy_owned(skip!(buf[cursor] != b':').to_vec());
        cursor += 1;
        skip!(buf[cursor] == b' ');

        let header_value = String::from_utf8_lossy_owned(skip_until_break!().to_vec());
        cursor += 1;

        headers.entry(header_name.to_ascii_lowercase())
            .or_insert_with(Vec::new)
            .push(header_value);

        append!(1);
        if buf[cursor] == b'\r' || buf[cursor] == b'\n' {
            skip_until_break!();
            cursor += 1;
            break;
        }
    }

    Ok(Request {
        method,
        path,
        headers,
        ip: addr.clone(),
    })
}
