//! Request and response types for the Bivia API.

use serde::{Deserialize, Deserializer, Serialize};
use std::collections::HashMap;

/// Deserialize `null` as `T::default()` (in addition to `#[serde(default)]` for missing keys).
///
/// Prevents serde failures when the API returns `"value": null` or `"selected": null`
/// on abstention for `Vec<T>` fields.
fn deserialize_null_default<'de, D, T>(deserializer: D) -> Result<T, D::Error>
where
    T: Default + Deserialize<'de>,
    D: Deserializer<'de>,
{
    let opt = Option::deserialize(deserializer)?;
    Ok(opt.unwrap_or_default())
}

// ── Input references ────────────────────────────────────────────

/// An image provided by URL or base64.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ImageRef {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub b64: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mime: Option<String>,
}

/// An audio clip provided by URL or base64.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AudioRef {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub b64: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mime: Option<String>,
}

/// A document provided by URL or base64.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct DocumentRef {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub b64: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filename: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mime: Option<String>,
}

/// Signal sample payload: 2-D `[channels][timesteps]`, 1-D `[timesteps]`, or base64 buffer.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(untagged)]
pub enum SignalData {
    /// 2-D array of `[channels][timesteps]`.
    Matrix(Vec<Vec<f64>>),
    /// 1-D array of samples.
    Series(Vec<f64>),
    /// Base64-encoded raw numeric buffer (pair with `channels` and `dtype`).
    Base64(String),
}

impl From<Vec<Vec<f64>>> for SignalData {
    fn from(v: Vec<Vec<f64>>) -> Self {
        Self::Matrix(v)
    }
}

impl From<Vec<f64>> for SignalData {
    fn from(v: Vec<f64>) -> Self {
        Self::Series(v)
    }
}

impl From<String> for SignalData {
    fn from(s: String) -> Self {
        Self::Base64(s)
    }
}

impl From<&str> for SignalData {
    fn from(s: &str) -> Self {
        Self::Base64(s.to_string())
    }
}

/// A raw numeric signal for data-science decisions.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SignalRef {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Signal data (1-D, 2-D, or base64 buffer). Omit when uploading a `signal` multipart file.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<SignalData>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub channels: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fs: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dtype: Option<String>,
}

/// A video clip provided by URL or base64.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct VideoRef {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub b64: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mime: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_edge: Option<i64>,
}

/// A single question string or a batch of questions for question-array batching.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(untagged)]
pub enum QuestionInput {
    /// A single question.
    Single(String),
    /// A list of questions evaluated over the same shared context (returns [`QuestionBatchResponse`]).
    Batch(Vec<String>),
}

impl Default for QuestionInput {
    fn default() -> Self {
        Self::Single(String::new())
    }
}

impl From<&str> for QuestionInput {
    fn from(s: &str) -> Self {
        Self::Single(s.to_string())
    }
}

impl From<String> for QuestionInput {
    fn from(s: String) -> Self {
        Self::Single(s)
    }
}

impl From<Vec<String>> for QuestionInput {
    fn from(v: Vec<String>) -> Self {
        Self::Batch(v)
    }
}

impl From<Vec<&str>> for QuestionInput {
    fn from(v: Vec<&str>) -> Self {
        Self::Batch(v.into_iter().map(String::from).collect())
    }
}

// ── Decision request params ─────────────────────────────────────

/// Parameters for `POST /boolean`.
#[derive(Debug, Clone, Serialize, Default)]
pub struct BooleanParams {
    pub question: QuestionInput,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub state: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub images: Option<Vec<ImageRef>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub audio: Option<Vec<AudioRef>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub documents: Option<Vec<DocumentRef>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub domain: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mode: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub think: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allow_abstain: Option<bool>,
}

/// Parameters for `POST /choice`.
#[derive(Debug, Clone, Serialize, Default)]
pub struct ChoiceParams {
    pub question: QuestionInput,
    pub choices: Vec<serde_json::Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub state: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub images: Option<Vec<ImageRef>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub audio: Option<Vec<AudioRef>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub documents: Option<Vec<DocumentRef>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub domain: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mode: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub think: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allow_abstain: Option<bool>,
}

/// Parameters for `POST /decide`.
#[derive(Debug, Clone, Serialize, Default)]
pub struct DecideParams {
    /// Question to answer, or a list of questions. May be omitted when an audio clip carries the spoken command.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub question: Option<QuestionInput>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub outcomes: Option<Vec<serde_json::Value>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub state: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub images: Option<Vec<ImageRef>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub audio: Option<Vec<AudioRef>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub documents: Option<Vec<DocumentRef>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub domain: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mode: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub think: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allow_abstain: Option<bool>,
}

/// Parameters for `POST /score`.
#[derive(Debug, Clone, Serialize, Default)]
pub struct ScoreParams {
    pub question: QuestionInput,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub range: Option<[f64; 2]>,
    /// Number of evenly spaced levels on the scale (2 to 26, default 11).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub buckets: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub state: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub images: Option<Vec<ImageRef>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub audio: Option<Vec<AudioRef>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub documents: Option<Vec<DocumentRef>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub domain: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mode: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub think: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allow_abstain: Option<bool>,
}

/// Parameters for `POST /set` (multi-select).
#[derive(Debug, Clone, Serialize, Default)]
pub struct SetParams {
    pub question: QuestionInput,
    pub options: Vec<serde_json::Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub state: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub images: Option<Vec<ImageRef>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub audio: Option<Vec<AudioRef>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub documents: Option<Vec<DocumentRef>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub domain: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mode: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub think: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allow_abstain: Option<bool>,
}

/// Parameters for `POST /span`.
#[derive(Debug, Clone, Serialize, Default)]
pub struct SpanParams {
    pub question: QuestionInput,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub state: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub images: Option<Vec<ImageRef>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub audio: Option<Vec<AudioRef>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub documents: Option<Vec<DocumentRef>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub domain: Option<String>,
    /// `/span` only accepts `"fast"`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mode: Option<String>,
    /// `/span` only accepts `false`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub think: Option<bool>,
}

/// Parameters for `POST /extract`.
#[derive(Debug, Clone, Serialize, Default)]
pub struct ExtractParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub question: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fields: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub state: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub documents: Option<Vec<DocumentRef>>,
}

/// Parameters for `POST /audio/attribute`.
#[derive(Debug, Clone, Serialize, Default)]
pub struct AudioAttributeParams {
    /// Attribute to classify: `"emotion"`, `"condition"`, or `"sound_event"`.
    pub attr: String,
    /// Exactly one audio clip (omit when sending the clip via `attribute_with_files`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub audio: Option<Vec<AudioRef>>,
}

/// Parameters for `POST /ground` (image or video grounding).
#[derive(Debug, Clone, Serialize, Default)]
pub struct GroundParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub question: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub images: Option<Vec<ImageRef>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub video: Option<VideoRef>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub domain: Option<String>,
    /// Images: `"fast"` (single best match) or `"deep"` (every match).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mode: Option<String>,
    /// Deep mode only: ignore regions smaller than this many patches (`>= 1`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_region_patches: Option<i64>,
    /// Video only: `"object"` or `"event"`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    /// Video only: seconds between coarse presence probes.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub coarse_step: Option<f64>,
    /// Video only: seconds; precision of the onset search.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fine_resolution: Option<f64>,
    /// Video only: also return bounding boxes on each hit's peak frame.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub boxes_on_hits: Option<bool>,
    /// Video only: maximum frames to examine.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_probes: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allow_abstain: Option<bool>,
}

/// Parameters for video grounding via unified `POST /ground`.
#[derive(Debug, Clone, Serialize, Default)]
pub struct VideoGroundParams {
    /// Video clip to scan (omit when uploading a `video` file via `video_with_files`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub video: Option<VideoRef>,
    /// What to locate in the video.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub question: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub domain: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub coarse_step: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fine_resolution: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub boxes_on_hits: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_probes: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allow_abstain: Option<bool>,
}

/// Parameters for `POST /v1/systemone` (batch).
#[derive(Debug, Clone, Serialize, Default)]
pub struct BatchParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub state: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub images: Option<Vec<ImageRef>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub audio: Option<Vec<AudioRef>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub documents: Option<Vec<DocumentRef>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub signals: Option<Vec<SignalRef>>,
    /// Named assets map: `{ name: { type: "image" | "audio", format, data_base64 } }`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub assets: Option<HashMap<String, serde_json::Value>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub questions: Option<HashMap<String, BatchQuestion>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mode: Option<String>,
}

/// A single question within a batch request.
#[derive(Debug, Clone, Serialize, Default)]
pub struct BatchQuestion {
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    pub question_type: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub instructions: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub question: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub criteria: Option<serde_json::Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub options: Option<Vec<serde_json::Value>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub levels: Option<Vec<serde_json::Value>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub buckets: Option<i64>,
}

/// Parameters for `POST /ds`.
#[derive(Debug, Clone, Serialize, Default)]
pub struct DataDecisionParams {
    pub question: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub signals: Option<Vec<SignalRef>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub state: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub images: Option<Vec<ImageRef>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub audio: Option<Vec<AudioRef>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub documents: Option<Vec<DocumentRef>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub options: Option<Vec<serde_json::Value>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub domain: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mode: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub think: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allow_abstain: Option<bool>,
}

// ── Response types ──────────────────────────────────────────────

/// Verification status from deep mode.
#[derive(Debug, Clone, Default, Deserialize)]
pub struct Verification {
    pub performed: bool,
    pub result: String,
}

/// A character span in the input text.
#[derive(Debug, Clone, Deserialize)]
pub struct EvidenceSpan {
    pub start: i64,
    pub end: i64,
    pub text: String,
    #[serde(default)]
    pub document: Option<String>,
}

/// Evidence supporting a decision.
#[derive(Debug, Clone, Default, Deserialize)]
pub struct Evidence {
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub spans: Vec<EvidenceSpan>,
}

/// Per-document extraction status.
#[derive(Debug, Clone, Deserialize)]
pub struct DocumentNote {
    pub document: String,
    pub status: String,
    #[serde(default)]
    pub chars: Option<i64>,
    #[serde(default)]
    pub tokens: Option<i64>,
    #[serde(default)]
    pub truncated: Option<bool>,
    #[serde(default)]
    pub reason: Option<String>,
}

/// Response for boolean, choice, and categorical decide endpoints.
#[derive(Debug, Clone, Deserialize)]
pub struct CategoricalDecision {
    #[serde(rename = "type")]
    pub decision_type: String,
    #[serde(default)]
    pub value: Option<serde_json::Value>,
    #[serde(default)]
    pub probability: Option<f64>,
    #[serde(default)]
    pub distribution: Option<HashMap<String, f64>>,
    #[serde(default)]
    pub read_as: Option<serde_json::Value>,
    #[serde(default)]
    pub command: Option<String>,
    pub status: String,
    #[serde(default)]
    pub abstain: Option<bool>,
    #[serde(default)]
    pub abstain_reason: Option<String>,
    pub mode: String,
    #[serde(default)]
    pub think_allowed: Option<bool>,
    pub thought: bool,
    pub verification: Verification,
    pub evidence: Evidence,
    pub latency_ms: f64,
    pub model: String,
    #[serde(default)]
    pub policy: Option<String>,
    #[serde(default)]
    pub input_tokens: Option<i64>,
    #[serde(default)]
    pub context_tokens: Option<i64>,
    #[serde(default)]
    pub processed_tokens: Option<i64>,
    #[serde(default)]
    pub image_tokens: Option<i64>,
    #[serde(default)]
    pub document_tokens: Option<i64>,
    #[serde(default)]
    pub billable_tokens: Option<i64>,
    #[serde(default)]
    pub document_notes: Option<Vec<DocumentNote>>,
}

/// Response for `POST /boolean`. Value is `"yes"`, `"no"`, or null (abstained).
pub type BooleanDecision = CategoricalDecision;

/// Response for `POST /choice`. Value is the chosen option or null (abstained).
pub type ChoiceDecision = CategoricalDecision;

/// Response for the score endpoint.
#[derive(Debug, Clone, Deserialize)]
pub struct ScoreDecision {
    #[serde(rename = "type")]
    pub decision_type: String,
    #[serde(default)]
    pub value: Option<f64>,
    #[serde(default)]
    pub levels: Option<HashMap<String, f64>>,
    #[serde(default)]
    pub read_as: Option<serde_json::Value>,
    #[serde(default)]
    pub command: Option<String>,
    pub status: String,
    #[serde(default)]
    pub abstain: Option<bool>,
    #[serde(default)]
    pub abstain_reason: Option<String>,
    pub mode: String,
    #[serde(default)]
    pub think_allowed: Option<bool>,
    pub thought: bool,
    pub verification: Verification,
    pub evidence: Evidence,
    pub latency_ms: f64,
    pub model: String,
    #[serde(default)]
    pub policy: Option<String>,
    #[serde(default)]
    pub input_tokens: Option<i64>,
    #[serde(default)]
    pub context_tokens: Option<i64>,
    #[serde(default)]
    pub processed_tokens: Option<i64>,
    #[serde(default)]
    pub image_tokens: Option<i64>,
    #[serde(default)]
    pub document_tokens: Option<i64>,
    #[serde(default)]
    pub billable_tokens: Option<i64>,
    #[serde(default)]
    pub document_notes: Option<Vec<DocumentNote>>,
}

/// Response for the set endpoint.
#[derive(Debug, Clone, Deserialize)]
pub struct SetDecision {
    #[serde(rename = "type")]
    pub decision_type: String,
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub value: Vec<serde_json::Value>,
    #[serde(default)]
    pub probabilities: Option<HashMap<String, f64>>,
    #[serde(default)]
    pub read_as: Option<serde_json::Value>,
    #[serde(default)]
    pub command: Option<String>,
    pub status: String,
    #[serde(default)]
    pub abstain: Option<bool>,
    #[serde(default)]
    pub abstain_reason: Option<String>,
    pub mode: String,
    #[serde(default)]
    pub think_allowed: Option<bool>,
    pub thought: bool,
    pub verification: Verification,
    pub evidence: Evidence,
    pub latency_ms: f64,
    pub model: String,
    #[serde(default)]
    pub policy: Option<String>,
    #[serde(default)]
    pub input_tokens: Option<i64>,
    #[serde(default)]
    pub context_tokens: Option<i64>,
    #[serde(default)]
    pub processed_tokens: Option<i64>,
    #[serde(default)]
    pub image_tokens: Option<i64>,
    #[serde(default)]
    pub document_tokens: Option<i64>,
    #[serde(default)]
    pub billable_tokens: Option<i64>,
    #[serde(default)]
    pub document_notes: Option<Vec<DocumentNote>>,
}

/// Response for the span endpoint.
#[derive(Debug, Clone, Deserialize)]
pub struct SpanDecision {
    #[serde(rename = "type")]
    pub decision_type: String,
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub value: Vec<EvidenceSpan>,
    #[serde(default)]
    pub read_as: Option<serde_json::Value>,
    #[serde(default)]
    pub command: Option<String>,
    pub status: String,
    #[serde(default)]
    pub abstain: Option<bool>,
    #[serde(default)]
    pub abstain_reason: Option<String>,
    pub mode: String,
    #[serde(default)]
    pub think_allowed: Option<bool>,
    pub thought: bool,
    pub verification: Verification,
    pub evidence: Evidence,
    pub latency_ms: f64,
    pub model: String,
    #[serde(default)]
    pub policy: Option<String>,
    #[serde(default)]
    pub input_tokens: Option<i64>,
    #[serde(default)]
    pub context_tokens: Option<i64>,
    #[serde(default)]
    pub processed_tokens: Option<i64>,
    #[serde(default)]
    pub image_tokens: Option<i64>,
    #[serde(default)]
    pub document_tokens: Option<i64>,
    #[serde(default)]
    pub billable_tokens: Option<i64>,
    #[serde(default)]
    pub document_notes: Option<Vec<DocumentNote>>,
}

/// Polymorphic response for `POST /decide` and items in [`QuestionBatchResponse`].
///
/// Dispatches on the `"type"` field so auto-framed `ground`, `score`, `set`, `span`,
/// `boolean`, `choice`, and `decide` responses all deserialize cleanly without losing fields.
#[derive(Debug, Clone)]
pub enum DecideDecision {
    Categorical(CategoricalDecision),
    Score(ScoreDecision),
    Set(SetDecision),
    Span(SpanDecision),
    Ground(GroundDecision),
    Other(serde_json::Value),
}

impl DecideDecision {
    /// Returns the `"type"` discriminator string of this decision.
    pub fn decision_type(&self) -> &str {
        match self {
            Self::Categorical(d) => &d.decision_type,
            Self::Score(d) => &d.decision_type,
            Self::Set(d) => &d.decision_type,
            Self::Span(d) => &d.decision_type,
            Self::Ground(d) => &d.decision_type,
            Self::Other(v) => v.get("type").and_then(|t| t.as_str()).unwrap_or(""),
        }
    }

    /// Returns the `"status"` string (`"answered"` / `"abstained"`), if present.
    pub fn status(&self) -> Option<&str> {
        match self {
            Self::Categorical(d) => Some(&d.status),
            Self::Score(d) => Some(&d.status),
            Self::Set(d) => Some(&d.status),
            Self::Span(d) => Some(&d.status),
            Self::Ground(d) => {
                if d.status.is_empty() {
                    None
                } else {
                    Some(&d.status)
                }
            }
            Self::Other(v) => v.get("status").and_then(|s| s.as_str()),
        }
    }

    /// Returns the `read_as` metadata if `/decide` auto-framed the question.
    pub fn read_as(&self) -> Option<&serde_json::Value> {
        match self {
            Self::Categorical(d) => d.read_as.as_ref(),
            Self::Score(d) => d.read_as.as_ref(),
            Self::Set(d) => d.read_as.as_ref(),
            Self::Span(d) => d.read_as.as_ref(),
            Self::Ground(d) => d.read_as.as_ref(),
            Self::Other(v) => v.get("read_as"),
        }
    }

    pub fn as_categorical(&self) -> Option<&CategoricalDecision> {
        match self {
            Self::Categorical(d) => Some(d),
            _ => None,
        }
    }

    pub fn as_score(&self) -> Option<&ScoreDecision> {
        match self {
            Self::Score(d) => Some(d),
            _ => None,
        }
    }

    pub fn as_set(&self) -> Option<&SetDecision> {
        match self {
            Self::Set(d) => Some(d),
            _ => None,
        }
    }

    pub fn as_span(&self) -> Option<&SpanDecision> {
        match self {
            Self::Span(d) => Some(d),
            _ => None,
        }
    }

    pub fn as_ground(&self) -> Option<&GroundDecision> {
        match self {
            Self::Ground(d) => Some(d),
            _ => None,
        }
    }
}

impl<'de> Deserialize<'de> for DecideDecision {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let value = serde_json::Value::deserialize(deserializer)?;
        let kind = value.get("type").and_then(|v| v.as_str()).unwrap_or("");
        match kind {
            "ground" => serde_json::from_value(value)
                .map(Self::Ground)
                .map_err(serde::de::Error::custom),
            "score" => serde_json::from_value(value)
                .map(Self::Score)
                .map_err(serde::de::Error::custom),
            "set" => serde_json::from_value(value)
                .map(Self::Set)
                .map_err(serde::de::Error::custom),
            "span" => serde_json::from_value(value)
                .map(Self::Span)
                .map_err(serde::de::Error::custom),
            "boolean" | "choice" | "decide" => serde_json::from_value(value)
                .map(Self::Categorical)
                .map_err(serde::de::Error::custom),
            _ => match serde_json::from_value::<CategoricalDecision>(value.clone()) {
                Ok(c) => Ok(Self::Categorical(c)),
                Err(_) => Ok(Self::Other(value)),
            },
        }
    }
}

/// Response when `question` is passed as an array of strings to `/boolean`,
/// `/choice`, `/decide`, `/score`, `/set`, or `/span`.
#[derive(Debug, Clone, Deserialize)]
pub struct QuestionBatchResponse {
    pub model: String,
    pub count: i64,
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub results: Vec<DecideDecision>,
    pub usage: Usage,
}

// ── Audio attribute response types ──────────────────────────────

/// Response for `POST /audio/attribute`.
#[derive(Debug, Clone, Deserialize)]
pub struct AudioAttributeDecision {
    #[serde(rename = "type")]
    pub decision_type: String,
    pub attribute: String,
    #[serde(default)]
    pub value: Option<String>,
    #[serde(default)]
    pub label: Option<String>,
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub scores: HashMap<String, f64>,
    pub status: String,
    #[serde(default)]
    pub abstain: Option<bool>,
    #[serde(default)]
    pub abstain_reason: Option<String>,
    #[serde(default)]
    pub input_tokens: Option<i64>,
    #[serde(default)]
    pub image_tokens: Option<i64>,
    #[serde(default)]
    pub billable_tokens: Option<i64>,
}

// ── Data-science (/ds) response types ───────────────────────────

/// A single ranked statistical finding in [`InsightsDecision`].
#[derive(Debug, Clone, Deserialize)]
pub struct InsightItem {
    pub category: String,
    pub finding: String,
    pub confidence: f64,
    pub evidence: String,
    #[serde(default)]
    pub signal: Option<String>,
}

/// Deterministic ranked findings returned by `POST /ds` with `kind: "insights"`.
#[derive(Debug, Clone, Deserialize)]
pub struct InsightsDecision {
    #[serde(rename = "type")]
    pub decision_type: String,
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub value: Vec<String>,
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub insights: Vec<InsightItem>,
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub summary: String,
    pub status: String,
    #[serde(default)]
    pub abstain: Option<bool>,
    #[serde(default)]
    pub abstain_reason: Option<String>,
    #[serde(default)]
    pub input_tokens: Option<i64>,
    #[serde(default)]
    pub image_tokens: Option<i64>,
    #[serde(default)]
    pub billable_tokens: Option<i64>,
}

/// A sample index (and optional timestamp in seconds) in a signal.
#[derive(Debug, Clone, Deserialize)]
pub struct LocalizationPoint {
    pub index: i64,
    #[serde(default)]
    pub seconds: Option<f64>,
}

/// Start/end span of a localized event in a signal.
#[derive(Debug, Clone, Deserialize)]
pub struct LocalizationSpan {
    #[serde(default)]
    pub start: Option<LocalizationPoint>,
    #[serde(default)]
    pub end: Option<LocalizationPoint>,
}

/// A localized temporal event in [`LocalizationDecision`].
#[derive(Debug, Clone, Deserialize)]
pub struct LocalizationEvent {
    pub signal: String,
    pub kind: String,
    pub at: LocalizationPoint,
    #[serde(default)]
    pub span: Option<LocalizationSpan>,
    pub detail: String,
    pub confidence: f64,
}

/// Deterministic temporal localization returned by `POST /ds` with `kind: "when"`.
#[derive(Debug, Clone, Deserialize)]
pub struct LocalizationDecision {
    #[serde(rename = "type")]
    pub decision_type: String,
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub value: Vec<LocalizationEvent>,
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub summary: String,
    pub status: String,
    #[serde(default)]
    pub abstain: Option<bool>,
    #[serde(default)]
    pub abstain_reason: Option<String>,
    #[serde(default)]
    pub input_tokens: Option<i64>,
    #[serde(default)]
    pub image_tokens: Option<i64>,
    #[serde(default)]
    pub billable_tokens: Option<i64>,
}

/// Polymorphic response for `POST /ds`.
#[derive(Debug, Clone)]
pub enum DataDecision {
    Insights(InsightsDecision),
    Localization(LocalizationDecision),
    Set(SetDecision),
    Categorical(CategoricalDecision),
    Other(serde_json::Value),
}

impl DataDecision {
    /// Returns the `"type"` discriminator string of this decision.
    pub fn decision_type(&self) -> &str {
        match self {
            Self::Insights(d) => &d.decision_type,
            Self::Localization(d) => &d.decision_type,
            Self::Set(d) => &d.decision_type,
            Self::Categorical(d) => &d.decision_type,
            Self::Other(v) => v.get("type").and_then(|t| t.as_str()).unwrap_or(""),
        }
    }

    /// Returns the `"status"` string (`"answered"` / `"abstained"`), if present.
    pub fn status(&self) -> Option<&str> {
        match self {
            Self::Insights(d) => Some(&d.status),
            Self::Localization(d) => Some(&d.status),
            Self::Set(d) => Some(&d.status),
            Self::Categorical(d) => Some(&d.status),
            Self::Other(v) => v.get("status").and_then(|s| s.as_str()),
        }
    }

    pub fn as_insights(&self) -> Option<&InsightsDecision> {
        match self {
            Self::Insights(d) => Some(d),
            _ => None,
        }
    }

    pub fn as_localization(&self) -> Option<&LocalizationDecision> {
        match self {
            Self::Localization(d) => Some(d),
            _ => None,
        }
    }

    pub fn as_set(&self) -> Option<&SetDecision> {
        match self {
            Self::Set(d) => Some(d),
            _ => None,
        }
    }

    pub fn as_categorical(&self) -> Option<&CategoricalDecision> {
        match self {
            Self::Categorical(d) => Some(d),
            _ => None,
        }
    }
}

impl<'de> Deserialize<'de> for DataDecision {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let value = serde_json::Value::deserialize(deserializer)?;
        let kind = value.get("type").and_then(|v| v.as_str()).unwrap_or("");
        match kind {
            "insights" => serde_json::from_value(value)
                .map(Self::Insights)
                .map_err(serde::de::Error::custom),
            "localization" => serde_json::from_value(value)
                .map(Self::Localization)
                .map_err(serde::de::Error::custom),
            "set" => serde_json::from_value(value)
                .map(Self::Set)
                .map_err(serde::de::Error::custom),
            "boolean" | "choice" | "decide" => serde_json::from_value(value)
                .map(Self::Categorical)
                .map_err(serde::de::Error::custom),
            _ => match serde_json::from_value::<CategoricalDecision>(value.clone()) {
                Ok(c) => Ok(Self::Categorical(c)),
                Err(_) => Ok(Self::Other(value)),
            },
        }
    }
}

// ── Extract response types ──────────────────────────────────────

/// A single extracted field value with source offsets.
#[derive(Debug, Clone, Deserialize)]
pub struct ExtractValue {
    #[serde(rename = "type", default)]
    pub decision_type: Option<String>,
    #[serde(default)]
    pub field: Option<String>,
    #[serde(default)]
    pub value: Option<String>,
    #[serde(default)]
    pub start: Option<i64>,
    #[serde(default)]
    pub end: Option<i64>,
    #[serde(default)]
    pub confidence: Option<f64>,
    #[serde(default)]
    pub found: bool,
    #[serde(default)]
    pub grounded: Option<bool>,
    #[serde(default)]
    pub anchored: Option<bool>,
    #[serde(default)]
    pub document: Option<String>,
    #[serde(default)]
    pub truncated: Option<bool>,
}

/// Response for `POST /extract`.
#[derive(Debug, Clone, Deserialize)]
pub struct ExtractDecision {
    #[serde(rename = "type")]
    pub decision_type: String,
    #[serde(default)]
    pub field: Option<String>,
    #[serde(default)]
    pub values: Option<HashMap<String, ExtractValue>>,
    #[serde(default)]
    pub value: Option<String>,
    #[serde(default)]
    pub start: Option<i64>,
    #[serde(default)]
    pub end: Option<i64>,
    #[serde(default)]
    pub confidence: Option<f64>,
    #[serde(default)]
    pub found: Option<bool>,
    #[serde(default)]
    pub truncated: Option<bool>,
    #[serde(default)]
    pub grounded: Option<bool>,
    #[serde(default)]
    pub anchored: Option<bool>,
    #[serde(default)]
    pub document: Option<String>,
    #[serde(default)]
    pub input_tokens: Option<i64>,
    #[serde(default)]
    pub image_tokens: Option<i64>,
    #[serde(default)]
    pub document_tokens: Option<i64>,
    #[serde(default)]
    pub billable_tokens: Option<i64>,
    #[serde(default)]
    pub document_notes: Option<Vec<DocumentNote>>,
}

// ── Grounding response types ────────────────────────────────────

/// A detected bounding-box region in an image.
#[derive(Debug, Clone, Deserialize)]
pub struct GroundRegion {
    pub label: String,
    #[serde(rename = "box")]
    pub box_coords: Option<Vec<f64>>,
    #[serde(default)]
    pub score: Option<f64>,
}

/// Response for image grounding on `POST /ground`.
///
/// The live reply omits the decision envelope (`status`, `mode`, `thought`,
/// `verification`, `evidence`, `latency_ms`, `model`). Those fields stay on the
/// type and default to empty values when absent.
#[derive(Debug, Clone, Deserialize)]
pub struct GroundDecision {
    #[serde(rename = "type")]
    pub decision_type: String,
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub value: Vec<GroundRegion>,
    #[serde(default)]
    pub count: Option<i64>,
    #[serde(default)]
    pub found: Option<bool>,
    #[serde(default)]
    pub read_as: Option<serde_json::Value>,
    #[serde(default)]
    pub command: Option<String>,
    #[serde(default)]
    pub status: String,
    #[serde(default)]
    pub abstain_reason: Option<String>,
    #[serde(default)]
    pub mode: String,
    #[serde(default)]
    pub thought: bool,
    #[serde(default)]
    pub grounded: Option<bool>,
    #[serde(default)]
    pub verification: Verification,
    #[serde(default)]
    pub evidence: Evidence,
    #[serde(default)]
    pub latency_ms: f64,
    #[serde(default)]
    pub model: String,
    #[serde(default)]
    pub input_tokens: Option<i64>,
    #[serde(default)]
    pub context_tokens: Option<i64>,
    #[serde(default)]
    pub processed_tokens: Option<i64>,
    #[serde(default)]
    pub image_tokens: Option<i64>,
    #[serde(default)]
    pub billable_tokens: Option<i64>,
}

/// A temporal hit in a video scan.
#[derive(Debug, Clone, Deserialize)]
pub struct VideoHit {
    #[serde(default)]
    pub start: Option<f64>,
    #[serde(default)]
    pub end: Option<f64>,
    #[serde(default)]
    pub peak_t: Option<f64>,
    #[serde(default)]
    pub onset_t: Option<f64>,
    #[serde(default)]
    pub confidence: Option<f64>,
    #[serde(default)]
    pub boxes: Option<Vec<GroundRegion>>,
}

/// Response for video grounding on `POST /ground`.
#[derive(Debug, Clone, Deserialize)]
pub struct VideoGroundDecision {
    #[serde(rename = "type")]
    pub decision_type: String,
    pub kind: String,
    pub duration_s: f64,
    #[serde(default)]
    pub scanned: Option<i64>,
    #[serde(default)]
    pub truncated: Option<bool>,
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub hits: Vec<VideoHit>,
    #[serde(default)]
    pub audio: Option<serde_json::Value>,
    #[serde(default)]
    pub input_tokens: Option<i64>,
    #[serde(default)]
    pub image_tokens: Option<i64>,
    #[serde(default)]
    pub billable_tokens: Option<i64>,
}

// ── Batch response types ────────────────────────────────────────

/// Typed multi-select answer inside `BatchResponse.answers`.
#[derive(Debug, Clone, Deserialize)]
pub struct BatchSetAnswer {
    #[serde(rename = "type")]
    pub answer_type: String,
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub selected: Vec<serde_json::Value>,
    #[serde(default)]
    pub probabilities: Option<HashMap<String, f64>>,
    #[serde(default)]
    pub abstain: bool,
    #[serde(default)]
    pub abstain_reason: Option<String>,
    #[serde(default)]
    pub abstained: bool,
}

/// Token usage for a batch or question-array request.
#[derive(Debug, Clone, Deserialize)]
pub struct Usage {
    pub questions: i64,
    #[serde(default)]
    pub context_tokens: Option<i64>,
    pub input_tokens: i64,
    #[serde(default)]
    pub processed_tokens: Option<i64>,
    #[serde(default)]
    pub output_tokens: Option<i64>,
    pub billable_tokens: i64,
}

/// Response for `POST /v1/systemone`.
#[derive(Debug, Clone, Deserialize)]
pub struct BatchResponse {
    pub model: String,
    #[serde(default)]
    pub model_version: Option<String>,
    pub answers: HashMap<String, serde_json::Value>,
    pub usage: Usage,
}

// ── Models & Service response types ─────────────────────────────

/// A model entry from `GET /v1/models`.
#[derive(Debug, Clone, Deserialize)]
pub struct ModelInfo {
    pub name: String,
    #[serde(default)]
    pub version: Option<String>,
    #[serde(default)]
    pub aliases: Option<Vec<String>>,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub release_date: Option<String>,
}

/// Response for `GET /v1/models`.
#[derive(Debug, Clone, Deserialize)]
pub struct ModelList {
    pub models: Vec<ModelInfo>,
}

/// Modality capability flags.
#[derive(Debug, Clone, Deserialize)]
pub struct ModalityInfo {
    #[serde(default)]
    pub available: Option<bool>,
    #[serde(default)]
    pub grounding_available: Option<bool>,
    #[serde(default)]
    pub endpoint: Option<String>,
}

/// Response for `GET /capabilities`.
#[derive(Debug, Clone, Deserialize)]
pub struct Capabilities {
    #[serde(default)]
    pub model: Option<String>,
    #[serde(default)]
    pub decision_types: Option<Vec<String>>,
    #[serde(default)]
    pub modalities: Option<HashMap<String, ModalityInfo>>,
    #[serde(default)]
    pub evidence: Option<serde_json::Value>,
    #[serde(default)]
    pub abstention: Option<bool>,
    #[serde(default)]
    pub extraction: Option<serde_json::Value>,
    #[serde(default)]
    pub openapi: Option<String>,
}

/// Response for `GET /health`.
#[derive(Debug, Clone, Deserialize)]
pub struct Health {
    pub status: String,
    pub ready: bool,
    #[serde(default)]
    pub model: Option<String>,
    #[serde(default)]
    pub capabilities: Option<serde_json::Value>,
}

/// Response for `GET /ready`.
#[derive(Debug, Clone, Deserialize)]
pub struct Readiness {
    pub ready: bool,
}
