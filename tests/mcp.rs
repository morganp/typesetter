//! Drives `typesetter mcp` over stdio with raw JSON-RPC, as a client would.

use serde_json::{Value, json};
use std::io::{BufRead, BufReader, Write};
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};

struct Client {
    child: Child,
    stdin: ChildStdin,
    stdout: BufReader<ChildStdout>,
    next_id: u64,
}

impl Client {
    fn start() -> Self {
        let mut child = Command::new(env!("CARGO_BIN_EXE_typesetter"))
            .arg("mcp")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .unwrap();
        let stdin = child.stdin.take().unwrap();
        let stdout = BufReader::new(child.stdout.take().unwrap());
        let mut client = Self { child, stdin, stdout, next_id: 0 };
        let init = client.request(
            "initialize",
            json!({"protocolVersion": "2025-06-18", "capabilities": {},
                   "clientInfo": {"name": "test", "version": "0"}}),
        );
        assert_eq!(init["serverInfo"]["name"], "typesetter");
        assert!(init["instructions"].as_str().unwrap().contains("render_pdf"));
        client.send(json!({"jsonrpc": "2.0", "method": "notifications/initialized"}));
        client
    }

    fn send(&mut self, message: Value) {
        writeln!(self.stdin, "{message}").unwrap();
        self.stdin.flush().unwrap();
    }

    /// Send a request and return its `result`.
    fn request(&mut self, method: &str, params: Value) -> Value {
        self.next_id += 1;
        let id = self.next_id;
        self.send(json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params}));
        let mut line = String::new();
        self.stdout.read_line(&mut line).unwrap();
        let reply: Value = serde_json::from_str(&line).unwrap();
        assert_eq!(reply["id"], id, "unexpected reply: {reply}");
        reply["result"].clone()
    }

    fn render(&mut self, arguments: Value) -> Value {
        self.request("tools/call", json!({"name": "render_pdf", "arguments": arguments}))
    }
}

impl Drop for Client {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

#[test]
fn lists_one_tool_with_a_schema() {
    let mut client = Client::start();
    let tools = client.request("tools/list", json!({}));
    let tools = tools["tools"].as_array().unwrap();
    assert_eq!(tools.len(), 1);
    assert_eq!(tools[0]["name"], "render_pdf");
    let props = &tools[0]["inputSchema"]["properties"];
    for key in ["markdown_path", "markdown", "output_path", "toc", "template"] {
        assert!(props[key]["description"].is_string(), "{key} has no description");
    }
}

#[test]
fn renders_from_a_path_and_from_inline_text() {
    let mut client = Client::start();
    let dir = tempfile::tempdir().unwrap();
    let md = dir.path().join("note.md");
    std::fs::write(&md, "---\ntitle: Note\n---\n\nHello from a file.\n").unwrap();

    // Path in: the PDF lands beside the markdown.
    let result = client.render(json!({"markdown_path": md, "toc": true}));
    assert_eq!(result["isError"], false, "{result}");
    let out = &result["structuredContent"];
    // The table of contents takes a page of its own.
    assert_eq!(out["pages"], 2);
    let path = std::path::PathBuf::from(out["path"].as_str().unwrap());
    assert_eq!(path.file_name().unwrap(), "note.pdf");
    assert!(std::fs::read(&path).unwrap().starts_with(b"%PDF"));
    // The text block carries the same JSON for clients that ignore structured content.
    let text: Value = serde_json::from_str(result["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(&text, out);

    // Inline text with an explicit output path.
    let target = dir.path().join("sub/inline.pdf");
    let result = client.render(json!({"markdown": "# Inline", "output_path": target, "page": "letter"}));
    assert_eq!(result["isError"], false, "{result}");
    assert!(target.is_file());
}

#[test]
fn bad_calls_are_tool_errors_not_crashes() {
    let mut client = Client::start();
    for (arguments, expect) in [
        (json!({}), "give markdown_path or markdown"),
        (json!({"markdown": "# x", "markdown_path": "/tmp/x.md"}), "not both"),
        (json!({"markdown_path": "relative.md"}), "absolute path"),
        (json!({"markdown_path": "/no/such/file.md"}), "reading /no/such/file.md"),
        (json!({"markdown": "# x", "output_path": "/tmp/x.pdf", "accent": "red"}), "accent"),
    ] {
        let result = client.render(arguments.clone());
        assert_eq!(result["isError"], true, "{arguments} gave {result}");
        let text = result["content"][0]["text"].as_str().unwrap();
        assert!(text.contains(expect), "{arguments} gave {text:?}");
    }
    // The server is still alive after the failures.
    assert!(client.request("ping", json!({})).is_object());
}
