use std::net::{TcpListener, TcpStream};
use std::io::{Read, Write};
use std::fs;

fn handle_client(mut stream: TcpStream) -> std::io::Result<()> {
    // Read request info
    let mut buffer = [0u8; 512];
    stream.read(&mut buffer)?;
    println!("Request info {}", String::from_utf8_lossy(&buffer));

    // match request type
    let prefix = b"GET / HTTP/1.1\r\n";
    let (status, content) = match buffer.starts_with(prefix) {
        true => {
            let _status = "HTTP/1.1 200 OK";
            let _content = fs::read_to_string("hello.html")?;
            (_status, _content)
        },
        false => {
            let _status = "HTTP/1.1 404 NOT FOUND";
            let _content = fs::read_to_string("404.html")?;
            (_status, _content)
        },
    };

    // Construct response
    let response = format!(
        "{}\r\nContent-Length: {}\r\nContent-Type: text/html\r\n\r\n{}",
        status,
        content.len(),
        content
    );

    // Write back
    stream.write_all(response.as_bytes())?;
    stream.flush()?;

    Ok(())
}

fn main() -> std::io::Result<()> {
    let listener = TcpListener::bind("127.0.0.1:2333")?;
    for stream in listener.incoming() {
        handle_client(stream?)?;
    }
    Ok(())
}