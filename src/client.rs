use std::collections::HashMap;
use std::time::Duration;

use reqwest::header::{HeaderMap, HeaderName, HeaderValue, AUTHORIZATION};
use reqwest::multipart;

use crate::error::BiviaError;
use crate::resources::{
    AudioResource, BatchResource, DataResource, DecisionsResource, ExtractResource,
    GroundingResource, ModelsResource, ServiceResource,
};

/// A file to attach via multipart upload.
///
/// Use this with `_with_files` methods to send files directly instead of
/// base64-encoding them in JSON.
///
/// ```no_run
/// # fn main() -> std::io::Result<()> {
/// let file = bivia::FileUpload::new("image", "photo.jpg", std::fs::read("photo.jpg")?);
/// # let _ = file;
/// # Ok(())
/// # }
/// ```
#[derive(Debug, Clone)]
pub struct FileUpload {
    /// The part name: `"image"`, `"audio"`, `"document"`, `"video"`, or `"signal"`.
    pub field: String,
    /// Filename hint (e.g. `"photo.jpg"`).
    pub filename: String,
    /// Raw file bytes.
    pub data: Vec<u8>,
}

impl FileUpload {
    /// Create a new file upload part.
    pub fn new(field: impl Into<String>, filename: impl Into<String>, data: Vec<u8>) -> Self {
        Self {
            field: field.into(),
            filename: filename.into(),
            data,
        }
    }
}

const VERSION: &str = env!("CARGO_PKG_VERSION");
const DEFAULT_BASE_URL: &str = "https://api.articul8.ai/bivia";
const DEFAULT_TIMEOUT_SECS: u64 = 60;
const DEFAULT_MAX_RETRIES: u32 = 2;
const CLIENT_APP_HEADER: &str = "x-a8-client-app";

/// The Bivia API client.
///
/// Reads `A8_API_KEY` from the environment by default. Use [`ClientBuilder`] via
/// [`Client::builder()`] for full control over API key, base URL, timeout, retries,
/// and default headers.
pub struct Client {
    pub(crate) http: reqwest::Client,
    pub(crate) base_url: String,
    pub(crate) max_retries: u32,
}

impl Client {
    /// Create a new client, reading `A8_API_KEY` from the environment.
    pub fn new() -> crate::error::Result<Self> {
        let api_key = std::env::var("A8_API_KEY").map_err(|_| BiviaError::MissingApiKey)?;
        Ok(ClientBuilder::default().api_key(api_key).build())
    }

    /// Create a builder for full configuration control.
    pub fn builder() -> ClientBuilder {
        ClientBuilder::default()
    }

    /// Access the Decisions resource (boolean, choice, decide, score, set, span).
    pub fn decisions(&self) -> DecisionsResource<'_> {
        DecisionsResource { client: self }
    }

    /// Access the Extract resource (exact field extraction from documents).
    pub fn extract(&self) -> ExtractResource<'_> {
        ExtractResource { client: self }
    }

    /// Access the Grounding resource (image and video grounding).
    pub fn grounding(&self) -> GroundingResource<'_> {
        GroundingResource { client: self }
    }

    /// Access the Audio resource (audio attribute classification).
    pub fn audio(&self) -> AudioResource<'_> {
        AudioResource { client: self }
    }

    /// Access the Batch resource (multiple typed questions in one request).
    pub fn batch(&self) -> BatchResource<'_> {
        BatchResource { client: self }
    }

    /// Access the Data Science resource (decisions over raw signals).
    pub fn data(&self) -> DataResource<'_> {
        DataResource { client: self }
    }

    /// Access the Models resource (list models, get capabilities).
    pub fn models(&self) -> ModelsResource<'_> {
        ModelsResource { client: self }
    }

    /// Access the Service resource (health and readiness checks).
    pub fn service(&self) -> ServiceResource<'_> {
        ServiceResource { client: self }
    }

    /// Send a POST request with retries on 429/5xx.
    pub(crate) async fn post<T, R>(&self, path: &str, body: &T) -> crate::error::Result<R>
    where
        T: serde::Serialize,
        R: serde::de::DeserializeOwned,
    {
        let url = format!("{}{}", self.base_url, path);
        let mut last_err = None;

        for attempt in 0..=self.max_retries {
            match self.http.post(&url).json(body).send().await {
                Ok(resp) => {
                    let status = resp.status().as_u16();
                    let retry_after = parse_retry_after(&resp);
                    let text = resp.text().await.unwrap_or_default();

                    if status >= 400 {
                        let message = parse_error_message(&text);
                        let err = BiviaError::Api {
                            status,
                            message,
                            body: text,
                        };
                        if status == 429 || status >= 500 {
                            last_err = Some(err);
                            if attempt < self.max_retries {
                                tokio::time::sleep(retry_delay(attempt, retry_after)).await;
                            }
                            continue;
                        }
                        return Err(err);
                    }
                    return serde_json::from_str(&text).map_err(BiviaError::from);
                }
                Err(e) => {
                    last_err = Some(BiviaError::from(e));
                    if attempt < self.max_retries {
                        tokio::time::sleep(retry_delay(attempt, None)).await;
                    }
                    continue;
                }
            }
        }
        Err(last_err.unwrap())
    }

    /// Send a POST request with file attachments via multipart/form-data.
    ///
    /// The JSON params go in a `json` text part; each [`FileUpload`] becomes a
    /// binary part (`image`, `audio`, `document`, `video`, or `signal`).
    pub(crate) async fn post_multipart<T, R>(
        &self,
        path: &str,
        body: &T,
        files: Vec<FileUpload>,
    ) -> crate::error::Result<R>
    where
        T: serde::Serialize,
        R: serde::de::DeserializeOwned,
    {
        let url = format!("{}{}", self.base_url, path);
        let json_str = serde_json::to_string(body).map_err(BiviaError::from)?;
        let mut last_err = None;

        for attempt in 0..=self.max_retries {
            let mut form = multipart::Form::new().text("json", json_str.clone());

            for f in &files {
                let mime = infer_mime(&f.filename, &f.data);
                let part = multipart::Part::bytes(f.data.clone())
                    .file_name(f.filename.clone())
                    .mime_str(mime)
                    .unwrap_or_else(|_| {
                        multipart::Part::bytes(f.data.clone()).file_name(f.filename.clone())
                    });
                form = form.part(f.field.clone(), part);
            }

            match self.http.post(&url).multipart(form).send().await {
                Ok(resp) => {
                    let status = resp.status().as_u16();
                    let retry_after = parse_retry_after(&resp);
                    let text = resp.text().await.unwrap_or_default();

                    if status >= 400 {
                        let message = parse_error_message(&text);
                        let err = BiviaError::Api {
                            status,
                            message,
                            body: text,
                        };
                        if status == 429 || status >= 500 {
                            last_err = Some(err);
                            if attempt < self.max_retries {
                                tokio::time::sleep(retry_delay(attempt, retry_after)).await;
                            }
                            continue;
                        }
                        return Err(err);
                    }
                    return serde_json::from_str(&text).map_err(BiviaError::from);
                }
                Err(e) => {
                    last_err = Some(BiviaError::from(e));
                    if attempt < self.max_retries {
                        tokio::time::sleep(retry_delay(attempt, None)).await;
                    }
                    continue;
                }
            }
        }
        Err(last_err.unwrap())
    }

    /// Send a GET request with retries on 429/5xx.
    pub(crate) async fn get<R>(&self, path: &str) -> crate::error::Result<R>
    where
        R: serde::de::DeserializeOwned,
    {
        let url = format!("{}{}", self.base_url, path);
        let mut last_err = None;

        for attempt in 0..=self.max_retries {
            match self.http.get(&url).send().await {
                Ok(resp) => {
                    let status = resp.status().as_u16();
                    let retry_after = parse_retry_after(&resp);
                    let text = resp.text().await.unwrap_or_default();

                    if status >= 400 {
                        let message = parse_error_message(&text);
                        let err = BiviaError::Api {
                            status,
                            message,
                            body: text,
                        };
                        if status == 429 || status >= 500 {
                            last_err = Some(err);
                            if attempt < self.max_retries {
                                tokio::time::sleep(retry_delay(attempt, retry_after)).await;
                            }
                            continue;
                        }
                        return Err(err);
                    }
                    return serde_json::from_str(&text).map_err(BiviaError::from);
                }
                Err(e) => {
                    last_err = Some(BiviaError::from(e));
                    if attempt < self.max_retries {
                        tokio::time::sleep(retry_delay(attempt, None)).await;
                    }
                    continue;
                }
            }
        }
        Err(last_err.unwrap())
    }
}

/// Builder for configuring a [`Client`].
pub struct ClientBuilder {
    api_key: Option<String>,
    base_url: Option<String>,
    timeout: Duration,
    max_retries: u32,
    extra_headers: HashMap<String, String>,
}

impl Default for ClientBuilder {
    fn default() -> Self {
        Self {
            api_key: None,
            base_url: None,
            timeout: Duration::from_secs(DEFAULT_TIMEOUT_SECS),
            max_retries: DEFAULT_MAX_RETRIES,
            extra_headers: HashMap::new(),
        }
    }
}

impl ClientBuilder {
    /// Set the API key directly (overrides `A8_API_KEY`).
    pub fn api_key(mut self, key: impl Into<String>) -> Self {
        self.api_key = Some(key.into());
        self
    }

    /// Override the base URL.
    pub fn base_url(mut self, url: impl Into<String>) -> Self {
        self.base_url = Some(url.into());
        self
    }

    /// Set the request timeout (default: 60s).
    pub fn timeout(mut self, d: Duration) -> Self {
        self.timeout = d;
        self
    }

    /// Set the max retries on 429/5xx (default: 2).
    pub fn max_retries(mut self, n: u32) -> Self {
        self.max_retries = n;
        self
    }

    /// Set extra headers sent on every request. Internal apps use this to
    /// override `X-A8-Client-App`. Reserved headers (`Authorization`, `Accept`,
    /// `Content-Type`) are filtered out.
    pub fn default_headers(mut self, headers: HashMap<String, String>) -> Self {
        self.extra_headers = headers;
        self
    }

    /// Build the client.
    pub fn build(self) -> Client {
        let api_key = self
            .api_key
            .or_else(|| std::env::var("A8_API_KEY").ok())
            .unwrap_or_default();
        let api_key = api_key.trim();
        let base_url = self
            .base_url
            .or_else(|| std::env::var("BIVIA_BASE_URL").ok())
            .unwrap_or_else(|| DEFAULT_BASE_URL.to_string())
            .trim_end_matches('/')
            .to_string();

        let headers = build_default_headers(api_key, &self.extra_headers);

        let http = reqwest::Client::builder()
            .default_headers(headers)
            .timeout(self.timeout)
            .build()
            .expect("failed to build HTTP client");

        Client {
            http,
            base_url,
            max_retries: self.max_retries,
        }
    }
}

fn build_default_headers(api_key: &str, extra_headers: &HashMap<String, String>) -> HeaderMap {
    let mut headers = HeaderMap::new();

    // Add caller-supplied extra headers, filtering out reserved ones.
    let reserved = ["authorization", "accept", "content-type"];
    let mut has_client_app = false;
    for (name, value) in extra_headers {
        if reserved.contains(&name.to_lowercase().as_str()) {
            continue;
        }
        if let (Ok(hn), Ok(hv)) = (
            HeaderName::from_bytes(name.as_bytes()),
            HeaderValue::from_str(value),
        ) {
            if hn.as_str() == CLIENT_APP_HEADER {
                has_client_app = true;
            }
            headers.insert(hn, hv);
        }
    }

    // Auto-set X-A8-Client-App if not overridden.
    if !has_client_app {
        if let Ok(val) = HeaderValue::from_str(&format!("bivia-rust/{VERSION}")) {
            headers.insert(HeaderName::from_static(CLIENT_APP_HEADER), val);
        }
    }

    if !api_key.is_empty() {
        if let Ok(val) = HeaderValue::from_str(&format!("Bearer {api_key}")) {
            headers.insert(AUTHORIZATION, val);
        }
    }

    headers
}

fn parse_retry_after(resp: &reqwest::Response) -> Option<f64> {
    resp.headers()
        .get("retry-after")
        .and_then(|v| v.to_str().ok())
        .and_then(|s| s.trim().parse::<f64>().ok())
}

pub(crate) fn parse_error_message(text: &str) -> String {
    let Ok(v) = serde_json::from_str::<serde_json::Value>(text) else {
        return text.to_string();
    };

    if let Some(detail) = v.get("detail") {
        if let Some(s) = detail.as_str() {
            return s.to_string();
        }
        if let Some(arr) = detail.as_array() {
            let parts: Vec<String> = arr
                .iter()
                .filter_map(|item| {
                    if let Some(s) = item.as_str() {
                        return Some(s.to_string());
                    }
                    let msg = item.get("msg").and_then(|m| m.as_str())?;
                    if let Some(loc) = item.get("loc").and_then(|l| l.as_array()) {
                        let path: Vec<String> = loc
                            .iter()
                            .filter_map(|seg| {
                                seg.as_str()
                                    .map(String::from)
                                    .or_else(|| seg.as_i64().map(|n| n.to_string()))
                            })
                            .collect();
                        if !path.is_empty() {
                            return Some(format!("{}: {}", path.join("."), msg));
                        }
                    }
                    Some(msg.to_string())
                })
                .collect();
            if !parts.is_empty() {
                return parts.join("; ");
            }
        }
    }

    if let Some(err) = v.get("error") {
        if let Some(s) = err.as_str() {
            return s.to_string();
        }
        if let Some(s) = err.get("message").and_then(|m| m.as_str()) {
            return s.to_string();
        }
    }

    if let Some(msg) = v.get("message").and_then(|m| m.as_str()) {
        return msg.to_string();
    }

    text.to_string()
}

pub(crate) fn retry_delay(attempt: u32, retry_after_secs: Option<f64>) -> Duration {
    if let Some(secs) = retry_after_secs {
        if secs.is_finite() && secs >= 0.0 {
            return Duration::from_secs_f64(secs.min(60.0));
        }
    }
    let ms = 500u64.saturating_mul(1u64 << attempt.min(4)).min(8_000);
    Duration::from_millis(ms)
}

pub(crate) fn infer_mime(filename: &str, data: &[u8]) -> &'static str {
    if let Some((_, ext)) = filename.rsplit_once('.') {
        match ext.to_ascii_lowercase().as_str() {
            "jpg" | "jpeg" => return "image/jpeg",
            "png" => return "image/png",
            "gif" => return "image/gif",
            "webp" => return "image/webp",
            "pdf" => return "application/pdf",
            "docx" => {
                return "application/vnd.openxmlformats-officedocument.wordprocessingml.document"
            }
            "pptx" => {
                return "application/vnd.openxmlformats-officedocument.presentationml.presentation"
            }
            "xlsx" => return "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
            "mp4" => return "video/mp4",
            "mov" => return "video/quicktime",
            "webm" => return "video/webm",
            "wav" => return "audio/wav",
            "mp3" => return "audio/mpeg",
            "m4a" => return "audio/mp4",
            "ogg" => return "audio/ogg",
            "flac" => return "audio/flac",
            "txt" => return "text/plain",
            "md" | "markdown" => return "text/markdown",
            "json" => return "application/json",
            "csv" => return "text/csv",
            "tsv" => return "text/tab-separated-values",
            "html" | "htm" => return "text/html",
            _ => {}
        }
    }
    if data.len() >= 3 && data[0] == 0xFF && data[1] == 0xD8 && data[2] == 0xFF {
        return "image/jpeg";
    }
    if data.len() >= 4 && &data[1..4] == b"PNG" {
        return "image/png";
    }
    if data.len() >= 4 && &data[0..4] == b"GIF8" {
        return "image/gif";
    }
    if data.len() >= 12 && &data[0..4] == b"RIFF" && &data[8..12] == b"WEBP" {
        return "image/webp";
    }
    if data.len() >= 12 && &data[0..4] == b"RIFF" && &data[8..12] == b"WAVE" {
        return "audio/wav";
    }
    if data.len() >= 4 && &data[0..4] == b"fLaC" {
        return "audio/flac";
    }
    if data.len() >= 4 && &data[0..4] == b"%PDF" {
        return "application/pdf";
    }
    if data.len() >= 8 && &data[4..8] == b"ftyp" {
        return "video/mp4";
    }
    "application/octet-stream"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn version_matches_cargo_pkg() {
        assert_eq!(crate::VERSION, "1.1.0");
    }

    #[test]
    fn builder_does_not_panic_on_invalid_api_key() {
        let _client = Client::builder()
            .api_key("invalid\nheader\rvalue")
            .build();
    }

    #[test]
    fn builder_accepts_default_headers() {
        let mut headers = HashMap::new();
        headers.insert("x-a8-client-app".to_string(), "bivia-mcp/1.1.0".to_string());
        headers.insert("x-custom-tag".to_string(), "trace-123".to_string());
        headers.insert("Authorization".to_string(), "Bearer evil".to_string());

        let merged = build_default_headers("test-key", &headers);
        assert_eq!(
            merged.get("x-a8-client-app").and_then(|v| v.to_str().ok()),
            Some("bivia-mcp/1.1.0")
        );
        assert_eq!(
            merged.get("x-custom-tag").and_then(|v| v.to_str().ok()),
            Some("trace-123")
        );
        assert_eq!(
            merged.get(AUTHORIZATION).and_then(|v| v.to_str().ok()),
            Some("Bearer test-key")
        );

        let _client = Client::builder()
            .api_key("test-key")
            .default_headers(headers)
            .build();
    }

    #[test]
    fn parse_error_message_formats() {
        assert_eq!(
            parse_error_message(r#"{"detail":"invalid model"}"#),
            "invalid model"
        );
        assert_eq!(
            parse_error_message(r#"{"message":"rate limit exceeded"}"#),
            "rate limit exceeded"
        );
        assert_eq!(
            parse_error_message(r#"{"error":"unauthorized"}"#),
            "unauthorized"
        );
        assert_eq!(
            parse_error_message(
                r#"{"detail":[{"loc":["body","question"],"msg":"Field required","type":"missing"}]}"#
            ),
            "body.question: Field required"
        );
        assert_eq!(parse_error_message("plain error"), "plain error");
    }

    #[test]
    fn retry_delay_respects_retry_after_and_backoff() {
        assert_eq!(retry_delay(0, Some(2.5)), Duration::from_secs_f64(2.5));
        assert_eq!(retry_delay(0, Some(120.0)), Duration::from_secs(60));
        assert_eq!(retry_delay(0, None), Duration::from_millis(500));
        assert_eq!(retry_delay(1, None), Duration::from_millis(1000));
        assert_eq!(retry_delay(2, None), Duration::from_millis(2000));
    }

    #[test]
    fn infer_mime_covers_v1_1_extensions_and_magic() {
        assert_eq!(infer_mime("clip.flac", b""), "audio/flac");
        assert_eq!(infer_mime("unknown", b"fLaC\x00\x00"), "audio/flac");
        assert_eq!(
            infer_mime("report.docx", b""),
            "application/vnd.openxmlformats-officedocument.wordprocessingml.document"
        );
        assert_eq!(
            infer_mime("deck.pptx", b""),
            "application/vnd.openxmlformats-officedocument.presentationml.presentation"
        );
        assert_eq!(
            infer_mime("sheet.xlsx", b""),
            "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet"
        );
        assert_eq!(infer_mime("notes.md", b""), "text/markdown");
        assert_eq!(infer_mime("data.tsv", b""), "text/tab-separated-values");
    }
}
