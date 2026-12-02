use std::io::{Read, Write};
use std::net::TcpStream;
use std::str;

fn main() {
    let mut connection = TcpStream::connect("127.0.0.1:9080").unwrap();
    connection.write("Hello".as_bytes()).unwrap();
    let mut buffer = [0; 5];
    let _ = connection.read(&mut buffer);
    println!(
        "Got response from server {}",
        str::from_utf8(&buffer).unwrap()
    );
}
