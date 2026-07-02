//importing necessary module from the Rust libraries
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};


fn handle_client(mut stream: TcpStream) {
    let mut buffer = [0; 1024];

    //this line read data from stream and store data it in buffer
    stream.read(&mut buffer).expect("Failed to read from client!");

    //handles invalid utf-8 encoded data
    let request = String::from_utf8_lossy(&buffer[..]);

    println!("Received request: {}", request);

    let response = "Hello, Client!".as_bytes();

    stream.write(response).expect("Failed to write response!");

}

//Entry point
//single threaded TCP - Server
fn main() {
    let listener = TcpListener::bind("127.0.0.1:8080").expect("Failed to bind to address");

    println!("Server listener on 127.0.0.1:8080");

    for stream in listener.incoming() {
        match stream {
            Ok(stream) => {
                std::thread::spawn(|| handle_client(stream));
            }
            Err(e) => {
                eprintln!("Failed to establish connection: {}", e);
                // stderr - standard error stream
            }
        }
    }
}