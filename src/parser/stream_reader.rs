use std::io::{Bytes, Read};

pub struct StreamReader<R: Read> {
    source: Bytes<R>,
    buffer: Option<char>,
}

impl<R: Read> StreamReader<R> {
    pub fn new(source: R) -> StreamReader<R> {
        return StreamReader {
            source: source.bytes(),
            buffer: None,
        };
    }

    fn next(&mut self) -> Option<char> {
        if let Some(c) = self.buffer {
            self.buffer = None;
            return Some(c);
        }
        let mut buf: [u8; 4] = [255, 0, 0, 0];
        let mut last: usize = 0;
        while std::str::from_utf8(&buf[0..=last]).is_err() {
            buf[last] = self.source.next()?.unwrap();
            last += 1;
            if last == (buf.len() + 1) {
                panic!("Source is not valid utf-8");
            }
        }
        return unsafe { std::str::from_utf8_unchecked(&buf[0..=last]).chars().nth(0) };
    }

    pub fn advance(&mut self) -> () {
        _ = self.next();
    }

    pub fn peek(&mut self) -> Option<char> {
        if self.buffer.is_none() {
            self.buffer = self.next();
        }
        return self.buffer;
    }

    pub fn consume_count(&mut self, count: u32) -> Result<String, String> {
        let mut result = String::new();
        for _ in [0..count] {
            result.push(self.next().ok_or(result.clone())?);
        }
        return Ok(result);
    }

    pub fn consume_while<F: Fn(char) -> bool>(&mut self, predicate: F) -> String {
        let mut result = String::new();
        loop {
            match self.peek() {
                Some(c) if predicate(c) => {
                    result.push(c);
                    self.advance();
                },
                _ => break,
            }
        }
        return result;
    }
}
