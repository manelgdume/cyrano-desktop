use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader};
use tokio::net::{TcpListener, TcpStream};

/// A web server for tests, which answers what each test says.
pub(crate) struct TestServer {
    pub url: String,
}

/// What the server was asked.
pub(crate) struct TestRequest {
    /// With its query.
    pub path: String,
    /// In lower case, a line each.
    pub headers: String,
    pub body: String,
}

impl TestServer {
    /// `answer` gives the status and the JSON of each reply.
    pub(crate) async fn start(answer: impl Fn(TestRequest) -> (u16, String) + Send + 'static) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let url = format!("http://{}", listener.local_addr().unwrap());
        tokio::spawn(async move {
            while let Ok((mut socket, _)) = listener.accept().await {
                let request = Self::read(&mut socket).await;
                let (status, body) = answer(request);
                let reply = format!(
                    "HTTP/1.1 {status} \r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                    body.len()
                );
                socket.write_all(reply.as_bytes()).await.unwrap();
            }
        });
        Self { url }
    }

    async fn read(socket: &mut TcpStream) -> TestRequest {
        let mut reader = BufReader::new(socket);
        let mut start = String::new();
        reader.read_line(&mut start).await.unwrap();
        let mut headers = String::new();
        while reader.read_line(&mut headers).await.unwrap() > 2 {}
        let headers = headers.to_lowercase();
        let length = headers
            .lines()
            .find_map(|line| line.strip_prefix("content-length: ")?.parse().ok())
            .unwrap_or(0);
        let mut body = vec![0; length];
        reader.read_exact(&mut body).await.unwrap();
        TestRequest {
            path: start.split(' ').nth(1).unwrap_or_default().to_string(),
            headers,
            body: String::from_utf8(body).unwrap(),
        }
    }
}
