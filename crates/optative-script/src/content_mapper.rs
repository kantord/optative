//! Serves a file format to the TypeScript compiler as a [content mapper], so that
//! `tsc`, `tsrs` and editors can type-check files that are not themselves
//! TypeScript.
//!
//! TypeScript 7.1 starts a mapper as a child process and asks it, over JSON-RPC on
//! stdin/stdout, to turn each file into a virtual TypeScript one. The mapper says
//! which parts of the virtual file were copied from the original, and the compiler
//! reports every error at its place in the original. The formats scripts are written
//! in here all lower by copying the author's code verbatim between bits of generated
//! code, so a list of copied ranges ([`VirtualFile::push_verbatim`]) is the whole map.
//!
//! [`serve`] is the protocol; the format is the closure it is given. The message
//! shapes are in `typescript/schemas/contentmapper.schema.json` of the npm package.
//!
//! [content mapper]: https://devblogs.microsoft.com/typescript/announcing-typescript-7-1/

use std::io::{self, BufRead, Write};
use std::ops::Range;

use serde_json::{Value, json};

/// `SpanMapKind.Verbatim`: positions inside the span map one to one.
const VERBATIM: u8 = 0;
/// JSON-RPC's "method not found".
const METHOD_NOT_FOUND: i32 = -32601;

/// The language the compiler reads a [`VirtualFile`] as.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Language {
    /// Type annotations are allowed.
    Tsx,
    /// Plain JavaScript, checked only when `checkJs` is on, and by the looser rules
    /// TypeScript has for code that carries no types.
    Jsx,
}

impl Language {
    fn extension(self) -> &'static str {
        match self {
            Self::Tsx => ".tsx",
            Self::Jsx => ".jsx",
        }
    }
}

/// Code generated from a file of another format.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VirtualFile {
    language: Language,
    text: String,
    spans: Vec<Span>,
}

/// A run of bytes copied unchanged from the original file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Span {
    virtual_start: usize,
    original_start: usize,
    len: usize,
}

impl VirtualFile {
    pub fn new(language: Language) -> Self {
        Self {
            language,
            text: String::new(),
            spans: Vec::new(),
        }
    }

    /// Appends generated code, which has no counterpart in the original file.
    pub fn push_generated(&mut self, code: &str) {
        self.text.push_str(code);
    }

    /// Appends `original[range]`, remembering where it came from.
    pub fn push_verbatim(&mut self, original: &str, range: Range<usize>) {
        self.spans.push(Span {
            virtual_start: self.text.len(),
            original_start: range.start,
            len: range.len(),
        });
        self.text.push_str(&original[range]);
    }

    pub fn text(&self) -> &str {
        &self.text
    }

    pub fn into_text(self) -> String {
        self.text
    }

    fn mappings(&self) -> Vec<Value> {
        self.spans
            .iter()
            .map(|s| json!([s.virtual_start, s.len, s.original_start, s.len, VERBATIM]))
            .collect()
    }
}

/// Why a file could not be turned into TypeScript, and the bytes of it to blame.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MapError {
    pub message: String,
    pub range: Range<usize>,
}

/// Answers a TypeScript compiler's requests until it closes `input`.
///
/// `source_name` prefixes the codes of errors `transform` returns. `transform` gets
/// a file's path and content.
pub fn serve(
    source_name: &str,
    transform: impl Fn(&str, &str) -> Result<VirtualFile, MapError>,
    mut input: impl BufRead,
    mut output: impl Write,
) -> io::Result<()> {
    while let Some(request) = read_message(&mut input)? {
        // A message without an id is a notification, which takes no answer.
        let Some(id) = request.get("id") else {
            continue;
        };
        let answer = match request["method"].as_str().unwrap_or_default() {
            "initialize" => Ok(json!({
                "positionEncoding": "utf-8",
                "diagnosticSource": source_name,
            })),
            "openProject" => Ok(json!({})),
            "closeProject" => Ok(Value::Null),
            "transform" => {
                let params = &request["params"];
                Ok(transform_result(transform(
                    params["fileName"].as_str().unwrap_or_default(),
                    params["content"].as_str().unwrap_or_default(),
                )))
            }
            method => Err(format!("unknown method '{method}'")),
        };
        let response = match answer {
            Ok(result) => json!({ "jsonrpc": "2.0", "id": id, "result": result }),
            Err(message) => json!({
                "jsonrpc": "2.0",
                "id": id,
                "error": { "code": METHOD_NOT_FOUND, "message": message },
            }),
        };
        write_message(&mut output, &response)?;
    }
    Ok(())
}

fn transform_result(result: Result<VirtualFile, MapError>) -> Value {
    match result {
        Ok(file) => json!({
            "text": file.text,
            "extension": file.language.extension(),
            "mappings": file.mappings(),
        }),
        Err(error) => json!({
            "text": "",
            "extension": Language::Tsx.extension(),
            "diagnostics": [{
                "messageText": error.message,
                "start": error.range.start,
                "length": error.range.len(),
                "code": 1,
            }],
        }),
    }
}

/// Reads one `Content-Length`-framed message, or `None` once the input has ended.
fn read_message(input: &mut impl BufRead) -> io::Result<Option<Value>> {
    let mut length = None;
    loop {
        let mut line = String::new();
        if input.read_line(&mut line)? == 0 {
            return Ok(None);
        }
        let line = line.trim_end();
        if line.is_empty() {
            break;
        }
        if let Some((name, value)) = line.split_once(':')
            && name.eq_ignore_ascii_case("content-length")
        {
            length = value.trim().parse().ok();
        }
    }
    let length =
        length.ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "no Content-Length"))?;
    let mut body = vec![0; length];
    input.read_exact(&mut body)?;
    Ok(Some(serde_json::from_slice(&body)?))
}

fn write_message(output: &mut impl Write, message: &Value) -> io::Result<()> {
    let body = message.to_string();
    write!(output, "Content-Length: {}\r\n\r\n{body}", body.len())?;
    output.flush()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Sends `requests` to a server around `transform` and returns its answers.
    fn exchange(
        transform: impl Fn(&str, &str) -> Result<VirtualFile, MapError>,
        requests: &[Value],
    ) -> Vec<Value> {
        let mut input = Vec::new();
        for request in requests {
            write_message(&mut input, request).unwrap();
        }
        let mut output = Vec::new();
        serve("demo", transform, input.as_slice(), &mut output).unwrap();

        let mut output = output.as_slice();
        std::iter::from_fn(|| read_message(&mut output).unwrap()).collect()
    }

    fn transform_request(content: &str) -> Value {
        json!({
            "jsonrpc": "2.0", "id": "api1", "method": "transform",
            "params": { "fileName": "/x.demo", "content": content, "projectHandle": "p" },
        })
    }

    #[test]
    fn verbatim_code_is_mapped_in_bytes() {
        let answers = exchange(
            |_, original| {
                let mut file = VirtualFile::new(Language::Jsx);
                file.push_generated("const x = ");
                file.push_verbatim(original, 4..original.len());
                Ok(file)
            },
            // `é` is two bytes, so a mapping counted in characters would be off by one.
            &[transform_request("# é\u{20}")],
        );
        assert_eq!(answers[0]["id"], "api1");
        assert_eq!(
            answers[0]["result"],
            json!({
                "text": "const x =  ",
                "extension": ".jsx",
                "mappings": [[10, 1, 4, 1, 0]],
            })
        );
    }

    #[test]
    fn a_failed_transform_is_a_diagnostic_at_its_range() {
        let answers = exchange(
            |_, _| {
                Err(MapError {
                    message: "nope".to_string(),
                    range: 2..5,
                })
            },
            &[transform_request("0123456")],
        );
        assert_eq!(
            answers[0]["result"]["diagnostics"],
            json!([{ "messageText": "nope", "start": 2, "length": 3, "code": 1 }])
        );
    }

    #[test]
    fn unknown_requests_get_an_error_and_notifications_no_answer() {
        let answers = exchange(
            |_, _| Ok(VirtualFile::new(Language::Tsx)),
            &[
                json!({ "jsonrpc": "2.0", "method": "someNotification" }),
                json!({ "jsonrpc": "2.0", "id": 1, "method": "someRequest" }),
            ],
        );
        assert_eq!(answers.len(), 1);
        assert_eq!(answers[0]["error"]["code"], METHOD_NOT_FOUND);
    }
}
