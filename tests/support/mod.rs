use serde_json::Value;
use serde_json::json;

use std::io::BufRead;
use std::io::BufReader;
use std::io::Read;
use std::io::Write;
use std::path::Path;
use std::process::Child;
use std::process::ChildStdout;
use std::process::Command;
use std::process::Stdio;

pub struct Session {
    child: Child,
    pub reader: BufReader<ChildStdout>,
    lsp: bool,
}

impl Session {
    pub fn start(command: &mut Command, mode: &str, cwd: &Path) -> Self {
        let mut child = command
            .current_dir(cwd)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let reader = BufReader::new(child.stdout.take().unwrap());
        Self {
            child,
            reader,
            lsp: mode == "lsp",
        }
    }

    pub fn initialize(&mut self) -> Value {
        let params = if self.lsp {
            json!({"capabilities":{}})
        } else {
            json!({"protocolVersion":"2025-11-25","capabilities":{},"clientInfo":{"name":"test","version":"1"}})
        };
        let init = self.request(1, "initialize", params);
        let method = if self.lsp {
            "initialized"
        } else {
            "notifications/initialized"
        };
        self.notify(method, json!({}));
        init
    }

    fn send(&mut self, message: Value) {
        let input = self.child.stdin.as_mut().unwrap();
        let body = message.to_string();
        if self.lsp {
            write!(input, "Content-Length: {}\r\n\r\n{}", body.len(), body).unwrap();
        } else {
            writeln!(input, "{body}").unwrap();
        }
    }

    pub fn read(&mut self) -> Value {
        let mut line = String::new();
        assert_ne!(self.reader.read_line(&mut line).unwrap(), 0);
        if self.lsp {
            let size: usize = line
                .trim()
                .strip_prefix("Content-Length: ")
                .unwrap()
                .parse()
                .unwrap();
            loop {
                line.clear();
                assert_ne!(self.reader.read_line(&mut line).unwrap(), 0);
                if line == "\r\n" {
                    break;
                }
            }
            let mut body = vec![0; size];
            self.reader.read_exact(&mut body).unwrap();
            serde_json::from_slice(&body).unwrap()
        } else {
            serde_json::from_str(&line).unwrap()
        }
    }

    pub fn request(&mut self, id: u32, method: &str, params: Value) -> Value {
        self.send(json!({"jsonrpc":"2.0","id":id,"method":method,"params":params}));
        let reply = self.read();
        assert_eq!(reply["id"], id, "{reply}");
        assert!(reply.get("result").is_some(), "{reply}");
        reply["result"].clone()
    }

    pub fn notify(&mut self, method: &str, params: Value) {
        self.send(json!({"jsonrpc":"2.0","method":method,"params":params}));
    }

    pub fn finish(mut self) {
        drop(self.child.stdin.take());
        assert!(self.child.wait().unwrap().success());
    }
}
