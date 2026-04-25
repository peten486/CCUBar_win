use serde::{Deserialize, Serialize};
use std::io::{self, BufRead, BufReader, Read, Write};

// ============================================================
// 메시지 타입
// ============================================================

#[derive(Deserialize)]
struct InMsg {
    #[serde(rename = "type")]
    kind: String,
    session_key: Option<String>,
    port: Option<u16>,
}

#[derive(Serialize)]
struct OutMsg {
    ok: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    error: Option<String>,
}

// ============================================================
// Native Messaging 프레이밍: 4바이트 LE length + UTF-8 JSON
// ============================================================

fn read_msg(reader: &mut impl Read) -> io::Result<Vec<u8>> {
    let mut len_buf = [0u8; 4];
    reader.read_exact(&mut len_buf)?;
    let len = u32::from_le_bytes(len_buf) as usize;
    let mut body = vec![0u8; len];
    reader.read_exact(&mut body)?;
    Ok(body)
}

fn write_msg(writer: &mut impl Write, data: &[u8]) -> io::Result<()> {
    let len = (data.len() as u32).to_le_bytes();
    writer.write_all(&len)?;
    writer.write_all(data)?;
    writer.flush()
}

fn send(writer: &mut impl Write, msg: &OutMsg) {
    if let Ok(bytes) = serde_json::to_vec(msg) {
        let _ = write_msg(writer, &bytes);
    }
}

// ============================================================
// 브리지에 sessionKey POST (raw TCP, reqwest 없이)
// ============================================================

fn push_to_bridge(session_key: &str, port: u16) -> bool {
    use std::net::TcpStream;

    // session_key에 JSON 위험 문자 이스케이프 (따옴표, 역슬래시)
    let escaped = session_key
        .replace('\\', "\\\\")
        .replace('"', "\\\"");
    let body = format!(r#"{{"session_key":"{}"}}"#, escaped);
    let req = format!(
        "POST /api/session_key HTTP/1.1\r\n\
         Host: 127.0.0.1:{port}\r\n\
         Content-Type: application/json\r\n\
         Content-Length: {len}\r\n\
         Connection: close\r\n\
         \r\n\
         {body}",
        len = body.len()
    );

    let Ok(mut stream) = TcpStream::connect(format!("127.0.0.1:{port}")) else {
        return false;
    };
    // 3초 타임아웃
    let _ = stream.set_read_timeout(Some(std::time::Duration::from_secs(3)));
    let _ = stream.set_write_timeout(Some(std::time::Duration::from_secs(3)));

    if stream.write_all(req.as_bytes()).is_err() {
        return false;
    }

    let mut reader = BufReader::new(&stream);
    let mut status_line = String::new();
    let _ = reader.read_line(&mut status_line);

    // HTTP/1.1 200 OK → true
    status_line.contains("200")
}

// ============================================================
// 메인
// ============================================================

fn main() {
    // Windows: stdin/stdout을 반드시 binary 모드로 설정.
    // 기본 텍스트 모드에서는 \n → \r\n 변환이 발생해 4바이트 length prefix가 깨짐.
    #[cfg(windows)]
    unsafe {
        libc::_setmode(0, libc::O_BINARY); // stdin  (fd 0)
        libc::_setmode(1, libc::O_BINARY); // stdout (fd 1)
    }

    let stdin  = io::stdin();
    let stdout = io::stdout();
    let mut reader = stdin.lock();
    let mut writer = stdout.lock();

    loop {
        let raw = match read_msg(&mut reader) {
            Ok(b)  => b,
            Err(_) => break, // EOF: Chrome이 파이프를 닫음 → 정상 종료
        };

        let msg: InMsg = match serde_json::from_slice(&raw) {
            Ok(m)  => m,
            Err(e) => {
                send(&mut writer, &OutMsg { ok: false, error: Some(format!("parse_error: {e}")) });
                continue;
            }
        };

        match msg.kind.as_str() {
            "push_session_key" => {
                let Some(key)  = msg.session_key else {
                    send(&mut writer, &OutMsg { ok: false, error: Some("missing session_key".into()) });
                    continue;
                };
                let port = msg.port.unwrap_or(7823);
                let ok = push_to_bridge(&key, port);
                send(&mut writer, &OutMsg { ok, error: if ok { None } else { Some("bridge_unreachable".into()) } });
            }
            "ping" => {
                send(&mut writer, &OutMsg { ok: true, error: None });
            }
            other => {
                send(&mut writer, &OutMsg { ok: false, error: Some(format!("unknown_type: {other}")) });
            }
        }
    }
}
