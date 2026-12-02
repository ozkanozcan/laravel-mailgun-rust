//! A tiny multipart/form-data parser for asserting the exact request Mailgun receives.
#![allow(dead_code)]

use wiremock::Request;

#[derive(Debug, Clone)]
pub struct Part {
    pub name: String,
    pub filename: Option<String>,
    pub content_type: Option<String>,
    pub body: Vec<u8>,
}

impl Part {
    pub fn text(&self) -> String {
        String::from_utf8_lossy(&self.body).into_owned()
    }
}

pub fn parts(request: &Request) -> Vec<Part> {
    let content_type = request
        .headers
        .get("content-type")
        .expect("content-type")
        .to_str()
        .expect("ascii");
    assert!(
        content_type.starts_with("multipart/form-data; boundary="),
        "{content_type}"
    );
    let boundary = format!(
        "--{}",
        content_type
            .split("boundary=")
            .nth(1)
            .expect("boundary")
            .trim_matches('"')
    );

    let body = &request.body;
    let delimiter = boundary.as_bytes();
    let mut starts = Vec::new();
    let mut index = 0;
    while let Some(found) = find(&body[index..], delimiter) {
        starts.push(index + found);
        index += found + delimiter.len();
    }

    let mut result = Vec::new();
    for pair in starts.windows(2) {
        // Skip the delimiter and its CRLF, drop the CRLF before the next delimiter.
        let chunk = &body[pair[0] + delimiter.len() + 2..pair[1] - 2];
        let split = find(chunk, b"\r\n\r\n").expect("headers end");
        let headers = String::from_utf8_lossy(&chunk[..split]).into_owned();
        let mut part = Part {
            name: String::new(),
            filename: None,
            content_type: None,
            body: chunk[split + 4..].to_vec(),
        };
        for line in headers.lines() {
            let lower = line.to_ascii_lowercase();
            if lower.starts_with("content-disposition:") {
                part.name = attribute(line, "name").expect("name");
                part.filename = attribute(line, "filename");
            } else if lower.starts_with("content-type:") {
                part.content_type = Some(line["content-type:".len()..].trim().to_owned());
            }
        }
        result.push(part);
    }

    result
}

fn attribute(line: &str, key: &str) -> Option<String> {
    let needle = format!("; {key}=\"");
    let start = line.find(&needle)? + needle.len();
    let end = line[start..].find('"')?;

    Some(line[start..start + end].to_owned())
}

fn find(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    haystack.windows(needle.len()).position(|window| window == needle)
}

/// All text values of a field, in order.
pub fn values(parts: &[Part], name: &str) -> Vec<String> {
    parts.iter().filter(|part| part.name == name).map(Part::text).collect()
}
