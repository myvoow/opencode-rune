//! Run with: cargo run --locked -p opencode-kit --example modal-contract
use std::{
    io::{BufRead, BufReader, Write},
    net::TcpListener,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
        mpsc,
    },
    thread,
    time::Duration,
};

use opencode_kit::modal::{CheckError, Secret, check_models};

const FIXTURE_TOKEN: &str = "wk-fixture.ws-example";
const DEADLINE: Duration = Duration::from_secs(3);

fn exchange(
    response: Option<(u16, &'static str)>,
    cancel_on_request: bool,
) -> Result<Vec<String>, CheckError> {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}/v1", listener.local_addr().unwrap());
    let cancelled = Arc::new(AtomicBool::new(false));
    let cancel_from_server = cancelled.clone();
    let (release, wait) = mpsc::channel();
    let server = thread::spawn(move || {
        let (mut socket, _) = listener.accept().unwrap();
        socket.set_read_timeout(Some(DEADLINE)).unwrap();
        let mut reader = BufReader::new(&mut socket);
        let mut line = String::new();
        reader.read_line(&mut line).unwrap();
        assert_eq!(line.trim_end(), "GET /v1/models HTTP/1.1");

        let mut bearer = false;
        loop {
            line.clear();
            assert!(reader.read_line(&mut line).unwrap() > 0);
            if line.trim().is_empty() {
                break;
            }
            if let Some((name, value)) = line.split_once(':') {
                bearer |= name.eq_ignore_ascii_case("authorization")
                    && value.trim() == format!("Bearer {FIXTURE_TOKEN}");
            }
        }
        assert!(bearer, "the request must use Bearer authentication");

        if cancel_on_request {
            cancel_from_server.store(true, Ordering::Relaxed);
        }
        if let Some((status, body)) = response {
            write!(
                socket,
                "HTTP/1.1 {status} Fixture\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            )
            .unwrap();
        } else {
            wait.recv_timeout(DEADLINE).unwrap();
        }
    });
    let timeout = if response.is_some() {
        DEADLINE
    } else {
        Duration::from_millis(750)
    };
    let result = check_models(&url, &Secret::new(FIXTURE_TOKEN.into()), timeout, || {
        cancelled.load(Ordering::Relaxed)
    });
    let _ = release.send(());
    server.join().unwrap();
    result
}

fn main() {
    let token = Secret::new(FIXTURE_TOKEN.into());
    assert_eq!(format!("{token:?}"), "[redacted]");
    assert_eq!(
        check_models("http://127.0.0.1:0/v1", &token, DEADLINE, || true),
        Err(CheckError::Cancelled)
    );
    for (value, error) in [
        ("", CheckError::Missing),
        ("contains\r\nextra-header", CheckError::Invalid),
    ] {
        assert_eq!(
            check_models(
                "http://127.0.0.1:0/v1",
                &Secret::new(value.into()),
                DEADLINE,
                || false
            ),
            Err(error)
        );
    }

    assert_eq!(
        exchange(
            Some((
                200,
                r#"{"object":"list","data":[{"id":"z.us-west.modal.direct"},{"id":"a.us-west.modal.direct","supported_features":["tools"]},{"id":"z.us-west.modal.direct"},{"id":null}]}"#
            )),
            false
        ),
        Ok(vec![
            "a.us-west.modal.direct".into(),
            "z.us-west.modal.direct".into()
        ])
    );
    assert_eq!(
        exchange(Some((200, r#"{"data":[]}"#)), false),
        Ok(Vec::new())
    );
    assert_eq!(
        exchange(Some((200, "{}")), false),
        Err(CheckError::Response)
    );
    for (status, error) in [
        (302, CheckError::Http(302)),
        (401, CheckError::Unauthorized),
        (403, CheckError::Forbidden),
        (429, CheckError::Http(429)),
        (503, CheckError::Http(503)),
        (504, CheckError::Timeout),
    ] {
        assert_eq!(exchange(Some((status, FIXTURE_TOKEN)), false), Err(error));
    }
    assert_eq!(exchange(None, false), Err(CheckError::Timeout));
    assert_eq!(
        exchange(Some((200, r#"{"data":[]}"#)), true),
        Err(CheckError::Cancelled)
    );
    println!("Modal HTTP contract passed");
}
