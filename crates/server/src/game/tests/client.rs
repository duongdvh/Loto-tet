use std::{
    io::{BufRead, BufReader, Read, Write},
    net::{SocketAddr, TcpStream},
    time::Duration,
};

use serde_json::Value;

// Client tối thiểu theo RFC 6455 cho test tích hợp qua TCP thật.
pub(super) struct Client {
    socket: BufReader<TcpStream>,
    sequence: u32,
}

impl Client {
    pub fn connect(addr: SocketAddr) -> Self {
        let socket = TcpStream::connect(addr).unwrap();
        socket
            .set_read_timeout(Some(Duration::from_secs(3)))
            .unwrap();
        socket
            .set_write_timeout(Some(Duration::from_secs(3)))
            .unwrap();
        let mut client = Self {
            socket: BufReader::new(socket),
            sequence: 0,
        };
        write!(client.socket.get_mut(), "GET /ws HTTP/1.1\r\nHost: {addr}\r\nConnection: Upgrade\r\nUpgrade: websocket\r\nSec-WebSocket-Version: 13\r\nSec-WebSocket-Key: dGhlIHNhbXBsZSBub25jZQ==\r\n\r\n").unwrap();
        let mut line = String::new();
        client.socket.read_line(&mut line).unwrap();
        assert!(line.starts_with("HTTP/1.1 101 "));
        while line != "\r\n" {
            line.clear();
            assert!(client.socket.read_line(&mut line).unwrap() > 0);
        }
        client
    }

    pub fn request(&mut self, mut body: Value) -> Value {
        self.sequence += 1;
        let id = self.sequence.to_string();
        body["request_id"] = id.clone().into();
        self.send_text(&body.to_string());
        self.read_until(|value| value["request_id"] == id)
    }

    pub fn send_text(&mut self, body: &str) {
        self.send_frame(1, body.as_bytes());
    }

    pub fn send_binary(&mut self, data: &[u8]) {
        self.send_frame(2, data);
    }

    pub fn close_and_wait(mut self) {
        self.send_frame(8, &1000_u16.to_be_bytes());
        loop {
            match self.read_frame() {
                Ok((8, _)) => return,
                Ok(_) => {}
                Err(error) if error.kind() == std::io::ErrorKind::UnexpectedEof => return,
                Err(error) => panic!("WebSocket chưa đóng: {error}"),
            }
        }
    }

    pub fn send_pong(&mut self, payload: &[u8]) {
        self.send_frame(10, payload);
    }

    fn send_frame(&mut self, opcode: u8, payload: &[u8]) {
        let mut frame = vec![0x80 | opcode];
        if payload.len() <= 125 {
            frame.push(0x80 | payload.len() as u8);
        } else {
            frame.push(0xfe);
            frame.extend_from_slice(&u16::try_from(payload.len()).unwrap().to_be_bytes());
        }
        let mask = [3, 12, 77, 214];
        frame.extend(mask);
        frame.extend(
            payload
                .iter()
                .enumerate()
                .map(|(index, value)| value ^ mask[index % 4]),
        );
        self.socket.get_mut().write_all(&frame).unwrap();
    }

    pub fn read_until(&mut self, pred: impl Fn(&Value) -> bool) -> Value {
        for _ in 0..128 {
            let (opcode, bytes) = self.read_frame().unwrap();
            if opcode == 9 {
                self.send_pong(&bytes);
            }
            if opcode == 1 {
                let value: Value = serde_json::from_slice(&bytes).unwrap();
                if pred(&value) {
                    return value;
                }
            }
        }
        panic!("Không nhận được message cần kiểm tra");
    }

    pub fn read_state(&mut self, pred: impl Fn(&Value) -> bool) -> Value {
        self.read_until(|value| value["type"] == "state" && pred(&value["room"]))
    }

    pub fn read_frame(&mut self) -> std::io::Result<(u8, Vec<u8>)> {
        let mut header = [0; 2];
        self.socket.read_exact(&mut header)?;
        assert_eq!(header[1] & 0x80, 0);
        let length = match header[1] {
            126 => {
                let mut data = [0; 2];
                self.socket.read_exact(&mut data)?;
                usize::from(u16::from_be_bytes(data))
            }
            127 => {
                let mut data = [0; 8];
                self.socket.read_exact(&mut data)?;
                usize::try_from(u64::from_be_bytes(data)).unwrap()
            }
            length => usize::from(length),
        };
        assert!(length <= 128 * 1024);
        let mut body = vec![0; length];
        self.socket.read_exact(&mut body)?;
        Ok((header[0] & 0x0f, body))
    }
}
