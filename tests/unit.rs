//! Unit tests for v1.1.0 request/response serialization and deserialization.

use bivia::types::*;
use serde_json::json;

#[test]
fn set_decision_handles_null_value_on_abstention() {
    let payload = json!({
        "type": "set",
        "value": null,
        "probabilities": {"a": 0.4, "b": 0.3},
        "status": "abstained",
        "abstain": true,
        "abstain_reason": "low_confidence",
        "mode": "fast",
        "thought": false,
        "verification": {"performed": false, "result": "skipped"},
        "evidence": {"spans": []},
        "latency_ms": 12.5,
        "model": "dec-1",
        "policy": "fast-1",
        "input_tokens": 120,
        "image_tokens": 0,
        "document_tokens": 0,
        "billable_tokens": 1000
    });

    let dec: SetDecision = serde_json::from_value(payload).unwrap();
    assert_eq!(dec.decision_type, "set");
    assert!(dec.value.is_empty());
    assert_eq!(dec.status, "abstained");
    assert_eq!(dec.abstain, Some(true));
    assert_eq!(dec.policy.as_deref(), Some("fast-1"));
    assert_eq!(dec.context_tokens, None);
    assert_eq!(dec.processed_tokens, None);
}

#[test]
fn span_decision_handles_null_value_and_document_evidence() {
    let payload = json!({
        "type": "span",
        "value": null,
        "status": "abstained",
        "abstain": true,
        "abstain_reason": "insufficient_evidence",
        "mode": "fast",
        "thought": false,
        "verification": {"performed": false, "result": "skipped"},
        "evidence": {
            "spans": [{"start": 0, "end": 5, "text": "hello", "document": "contract.pdf"}]
        },
        "latency_ms": 8.0,
        "model": "dec-1"
    });

    let dec: SpanDecision = serde_json::from_value(payload).unwrap();
    assert!(dec.value.is_empty());
    assert_eq!(
        dec.evidence.spans[0].document.as_deref(),
        Some("contract.pdf")
    );
}

#[test]
fn batch_set_answer_handles_null_selected_on_abstention() {
    let payload = json!({
        "type": "set",
        "selected": null,
        "probabilities": {"x": 0.48},
        "abstain": true,
        "abstain_reason": "readout_disagreement",
        "abstained": true
    });

    let ans: BatchSetAnswer = serde_json::from_value(payload).unwrap();
    assert_eq!(ans.answer_type, "set");
    assert!(ans.selected.is_empty());
    assert!(ans.abstain);
}

#[test]
fn ground_decision_handles_null_value_and_v1_1_fields() {
    let abstained = json!({
        "type": "ground",
        "value": null,
        "count": 0,
        "found": false,
        "grounded": true,
        "read_as": {"read_as": "ground", "question": "find logo"},
        "input_tokens": 500,
        "image_tokens": 480,
        "billable_tokens": 1000
    });
    let g: GroundDecision = serde_json::from_value(abstained).unwrap();
    assert!(g.value.is_empty());
    assert_eq!(g.count, Some(0));
    assert_eq!(g.found, Some(false));
    assert_eq!(g.grounded, Some(true));
    assert!(g.read_as.is_some());
    assert_eq!(g.context_tokens, None);
    assert_eq!(g.processed_tokens, None);
}

#[test]
fn video_ground_decision_deserializes_typed_boxes_and_audio() {
    let payload = json!({
        "type": "video_ground",
        "kind": "object",
        "duration_s": 30.0,
        "scanned": 12,
        "truncated": false,
        "hits": [{
            "start": 4.0,
            "end": 9.5,
            "peak_t": 6.5,
            "confidence": 0.91,
            "boxes": [{"label": "alarm lamp", "box": [100.0, 200.0, 300.0, 400.0], "score": 0.91}]
        }],
        "audio": {"transcript": "alarm active"},
        "input_tokens": 2400,
        "image_tokens": 2300,
        "billable_tokens": 2400
    });

    let dec: VideoGroundDecision = serde_json::from_value(payload).unwrap();
    assert_eq!(dec.decision_type, "video_ground");
    assert_eq!(dec.hits.len(), 1);
    let boxes = dec.hits[0].boxes.as_ref().unwrap();
    assert_eq!(boxes[0].label, "alarm lamp");
    assert_eq!(boxes[0].box_coords.as_ref().unwrap().len(), 4);
    assert!(dec.audio.is_some());
}

#[test]
fn data_decision_dispatches_insights_localization_set_and_categorical() {
    let insights_json = json!({
        "type": "insights",
        "value": ["Upward trend in temp"],
        "insights": [{
            "category": "change_point",
            "finding": "Step increase at sample 50",
            "confidence": 0.97,
            "evidence": "CUSUM z=4.2",
            "signal": "temp"
        }],
        "summary": "1 significant finding.",
        "status": "answered",
        "abstain": false,
        "abstain_reason": null,
        "input_tokens": 100,
        "image_tokens": 0,
        "billable_tokens": 1000
    });
    let d1: DataDecision = serde_json::from_value(insights_json).unwrap();
    let ins = d1.as_insights().expect("expected InsightsDecision");
    assert_eq!(ins.insights[0].signal.as_deref(), Some("temp"));
    assert_eq!(ins.insights[0].category, "change_point");

    let loc_json = json!({
        "type": "localization",
        "value": [{
            "signal": "pressure",
            "kind": "level_shift",
            "at": {"index": 42, "seconds": 4.2},
            "span": {
                "start": {"index": 40, "seconds": 4.0},
                "end": {"index": 45, "seconds": 4.5}
            },
            "detail": "Pressure shifted +15%",
            "confidence": 0.93
        }],
        "summary": "Detected 1 event.",
        "status": "answered",
        "abstain": false
    });
    let d2: DataDecision = serde_json::from_value(loc_json).unwrap();
    let loc = d2.as_localization().expect("expected LocalizationDecision");
    assert_eq!(loc.value[0].at.index, 42);
    assert_eq!(loc.value[0].at.seconds, Some(4.2));
    assert_eq!(loc.value[0].span.as_ref().unwrap().end.as_ref().unwrap().index, 45);

    let set_json = json!({
        "type": "set",
        "value": ["drift"],
        "probabilities": {"drift": 0.88, "spike": 0.12},
        "status": "answered",
        "mode": "fast",
        "thought": false,
        "verification": {"performed": false, "result": "skipped"},
        "evidence": {"spans": []},
        "latency_ms": 20.0,
        "model": "dec-1"
    });
    let d3: DataDecision = serde_json::from_value(set_json).unwrap();
    assert!(d3.as_set().is_some());
}

#[test]
fn decide_decision_handles_ground_score_and_spoken_command() {
    let ground_json = json!({
        "type": "ground",
        "value": [{"label": "dent", "box": [10.0, 20.0, 30.0, 40.0], "score": 0.85}],
        "count": 1,
        "found": true,
        "grounded": true,
        "read_as": {"read_as": "ground", "question": "dent"},
        "input_tokens": 512,
        "image_tokens": 500,
        "billable_tokens": 1000
    });
    let d: DecideDecision = serde_json::from_value(ground_json).unwrap();
    assert_eq!(d.decision_type(), "ground");
    let g = d.as_ground().expect("expected Ground variant");
    assert_eq!(g.count, Some(1));
    assert!(d.read_as().is_some());

    let score_json = json!({
        "type": "score",
        "value": 7.5,
        "levels": {"7": 0.5, "8": 0.5},
        "read_as": {"read_as": "score", "range": [0.0, 10.0]},
        "status": "answered",
        "mode": "fast",
        "thought": false,
        "verification": {"performed": false, "result": "skipped"},
        "evidence": {"spans": []},
        "latency_ms": 15.0,
        "model": "dec-1"
    });
    let s: DecideDecision = serde_json::from_value(score_json).unwrap();
    let sc = s.as_score().expect("expected Score variant");
    assert_eq!(sc.value, Some(7.5));
    assert!(sc.levels.is_some());
    assert!(sc.read_as.is_some());

    let spoken_json = json!({
        "type": "boolean",
        "value": "yes",
        "probability": 0.92,
        "distribution": {"yes": 0.92, "no": 0.08},
        "command": "Is the door open?",
        "read_as": {"read_as": "boolean", "question": "Is the door open?"},
        "status": "answered",
        "mode": "audio",
        "thought": false,
        "verification": {"performed": false, "result": "skipped"},
        "evidence": {"spans": []},
        "latency_ms": 30.0,
        "model": "dec-1"
    });
    let sp: DecideDecision = serde_json::from_value(spoken_json).unwrap();
    let cat = sp.as_categorical().expect("expected Categorical variant");
    assert_eq!(cat.command.as_deref(), Some("Is the door open?"));
    assert_eq!(cat.mode, "audio");
}

#[test]
fn audio_attribute_decision_round_trip() {
    let payload = json!({
        "type": "attribute",
        "attribute": "emotion",
        "value": "happy",
        "label": "happy",
        "scores": {"happy": 0.82, "neutral": 0.14, "angry": 0.04},
        "status": "answered",
        "abstain": false,
        "abstain_reason": null,
        "input_tokens": 320,
        "image_tokens": 0,
        "billable_tokens": 1000
    });
    let dec: AudioAttributeDecision = serde_json::from_value(payload).unwrap();
    assert_eq!(dec.decision_type, "attribute");
    assert_eq!(dec.attribute, "emotion");
    assert_eq!(dec.value.as_deref(), Some("happy"));
    assert_eq!(dec.scores.get("happy"), Some(&0.82));
}

#[test]
fn question_batch_response_and_question_input_serialization() {
    let params = BooleanParams {
        question: vec!["Is it urgent?", "Is it billing?"].into(),
        state: Some("Double charged today.".into()),
        ..Default::default()
    };
    let serialized = serde_json::to_value(&params).unwrap();
    assert_eq!(serialized["question"], json!(["Is it urgent?", "Is it billing?"]));

    let decide_audio = DecideParams {
        question: None,
        audio: Some(vec![AudioRef {
            url: Some("https://example.com/cmd.wav".into()),
            ..Default::default()
        }]),
        ..Default::default()
    };
    let decide_val = serde_json::to_value(&decide_audio).unwrap();
    assert!(decide_val.get("question").is_none());

    let batch_resp_json = json!({
        "model": "dec-1",
        "count": 2,
        "results": [
            {
                "type": "boolean",
                "value": "yes",
                "probability": 0.95,
                "status": "answered",
                "mode": "fast",
                "thought": false,
                "verification": {"performed": false, "result": "skipped"},
                "evidence": {"spans": []},
                "latency_ms": 5.0,
                "model": "dec-1"
            },
            {
                "type": "boolean",
                "value": "yes",
                "probability": 0.89,
                "status": "answered",
                "mode": "fast",
                "thought": false,
                "verification": {"performed": false, "result": "skipped"},
                "evidence": {"spans": []},
                "latency_ms": 5.0,
                "model": "dec-1"
            }
        ],
        "usage": {
            "questions": 2,
            "input_tokens": 150,
            "output_tokens": 0,
            "billable_tokens": 1000
        }
    });
    let resp: QuestionBatchResponse = serde_json::from_value(batch_resp_json).unwrap();
    assert_eq!(resp.count, 2);
    assert_eq!(resp.results.len(), 2);
    assert_eq!(resp.usage.context_tokens, None);
    assert_eq!(resp.usage.processed_tokens, None);
}

#[test]
fn extract_result_and_fields_result_deserialize_all_v1_1_fields() {
    let multi = json!({
        "type": "extract",
        "grounded": true,
        "values": {
            "notice_period": {
                "type": "extract",
                "field": "notice_period",
                "value": "60 days",
                "start": 42,
                "end": 49,
                "confidence": 0.96,
                "found": true,
                "grounded": true,
                "anchored": true,
                "document": "msa.pdf",
                "truncated": false
            }
        },
        "input_tokens": 300,
        "image_tokens": 0,
        "document_tokens": 250,
        "billable_tokens": 1000
    });
    let dec: ExtractDecision = serde_json::from_value(multi).unwrap();
    let v = &dec.values.as_ref().unwrap()["notice_period"];
    assert_eq!(v.decision_type.as_deref(), Some("extract"));
    assert_eq!(v.field.as_deref(), Some("notice_period"));
    assert_eq!(v.grounded, Some(true));
    assert_eq!(v.anchored, Some(true));
    assert_eq!(v.document.as_deref(), Some("msa.pdf"));
}

#[test]
fn signal_ref_supports_1d_2d_base64_and_none() {
    let s1 = SignalRef {
        name: Some("temp".into()),
        data: Some(vec![1.0, 2.0, 3.0].into()),
        fs: Some(10.0),
        ..Default::default()
    };
    assert_eq!(serde_json::to_value(&s1).unwrap()["data"], json!([1.0, 2.0, 3.0]));

    let s2 = SignalRef {
        data: Some(vec![vec![1.0, 2.0], vec![3.0, 4.0]].into()),
        ..Default::default()
    };
    assert_eq!(
        serde_json::to_value(&s2).unwrap()["data"],
        json!([[1.0, 2.0], [3.0, 4.0]])
    );

    let s3 = SignalRef {
        data: Some("AAAA".into()),
        channels: Some(1),
        dtype: Some("float32".into()),
        ..Default::default()
    };
    assert_eq!(serde_json::to_value(&s3).unwrap()["data"], json!("AAAA"));

    let s4 = SignalRef {
        name: Some("uploaded".into()),
        data: None,
        ..Default::default()
    };
    assert!(serde_json::to_value(&s4).unwrap().get("data").is_none());
}

#[test]
fn service_models_and_capabilities_deserialize() {
    let health: Health = serde_json::from_value(json!({
        "status": "ok",
        "ready": true,
        "model": "dec-1",
        "capabilities": {"abstention": true},
        "extra_operational_field": 123
    }))
    .unwrap();
    assert!(health.ready);
    assert_eq!(health.status, "ok");

    let ready: Readiness = serde_json::from_value(json!({"ready": true})).unwrap();
    assert!(ready.ready);

    let models: ModelList = serde_json::from_value(json!({
        "models": [{
            "name": "dec-1",
            "version": "0.2.0",
            "aliases": ["latest"],
            "description": "Calibrated decision engine",
            "release_date": "2026-01-01"
        }]
    }))
    .unwrap();
    assert_eq!(models.models[0].version.as_deref(), Some("0.2.0"));

    let caps: Capabilities = serde_json::from_value(json!({
        "model": "dec-1",
        "decision_types": ["boolean", "choice"],
        "modalities": {
            "audio": {"available": true, "endpoint": "/audio/attribute"}
        },
        "extraction": {"available": true},
        "openapi": "/openapi.json"
    }))
    .unwrap();
    assert_eq!(caps.openapi.as_deref(), Some("/openapi.json"));
    assert_eq!(
        caps.modalities.as_ref().unwrap()["audio"]
            .endpoint
            .as_deref(),
        Some("/audio/attribute")
    );
}

#[test]
fn null_safety_and_data_decision_status_and_single_extract() {
    // AudioAttributeDecision with scores: null
    let audio: AudioAttributeDecision = serde_json::from_value(json!({
        "type": "attribute",
        "attribute": "emotion",
        "value": null,
        "label": null,
        "scores": null,
        "status": "abstained",
        "abstain": true
    }))
    .unwrap();
    assert!(audio.scores.is_empty());

    // InsightsDecision with summary: null + DataDecision::status()
    let d_ins: DataDecision = serde_json::from_value(json!({
        "type": "insights",
        "value": null,
        "insights": null,
        "summary": null,
        "status": "abstained"
    }))
    .unwrap();
    assert_eq!(d_ins.status(), Some("abstained"));
    assert_eq!(d_ins.as_insights().unwrap().summary, "");

    // LocalizationDecision with summary: null
    let d_loc: DataDecision = serde_json::from_value(json!({
        "type": "localization",
        "value": null,
        "summary": null,
        "status": "abstained"
    }))
    .unwrap();
    assert_eq!(d_loc.status(), Some("abstained"));
    assert_eq!(d_loc.as_localization().unwrap().summary, "");

    // Single-field ExtractDecision
    let single: ExtractDecision = serde_json::from_value(json!({
        "type": "extract",
        "field": "deductible",
        "value": "$500",
        "start": 10,
        "end": 14,
        "confidence": 0.99,
        "found": true,
        "grounded": true,
        "anchored": true,
        "document": "policy.pdf",
        "truncated": false
    }))
    .unwrap();
    assert_eq!(single.field.as_deref(), Some("deductible"));
    assert_eq!(single.value.as_deref(), Some("$500"));
    assert_eq!(single.found, Some(true));
    assert!(single.values.is_none());
}

#[tokio::test]
async fn http_mock_headers_retry_after_and_ground_image_guard() {
    use std::io::{Read, Write};
    use std::net::TcpListener;
    use std::sync::{Arc, Mutex};

    // 1. GroundParams with video passed to grounding().image() is rejected client-side
    let dummy = bivia::Client::builder()
        .api_key("test-key")
        .base_url("http://127.0.0.1:1")
        .build();
    let err = dummy
        .grounding()
        .image(GroundParams {
            question: Some("alarm".into()),
            video: Some(VideoRef {
                url: Some("https://example.com/a.mp4".into()),
                ..Default::default()
            }),
            ..Default::default()
        })
        .await
        .expect_err("expected video in grounding().image() to fail");
    assert!(err.to_string().contains("grounding().video()"));

    // 2. Local HTTP mock server for X-A8-Client-App, multi-value headers, trimmed API key, and Retry-After
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    let captured_reqs: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
    let captured_clone = Arc::clone(&captured_reqs);

    let handle = std::thread::spawn(move || {
        for idx in 0..2 {
            let (mut stream, _) = listener.accept().unwrap();
            let mut buf = [0u8; 4096];
            let n = stream.read(&mut buf).unwrap_or(0);
            captured_clone
                .lock()
                .unwrap()
                .push(String::from_utf8_lossy(&buf[..n]).to_string());

            let resp = if idx == 0 {
                "HTTP/1.1 429 Too Many Requests\r\nContent-Type: application/json\r\nRetry-After:  0.01 \r\nContent-Length: 26\r\nConnection: close\r\n\r\n{\"message\":\"rate limited\"}"
            } else {
                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: 14\r\nConnection: close\r\n\r\n{\"ready\":true}"
            };
            let _ = stream.write_all(resp.as_bytes());
        }
    });

    let mut extra = std::collections::HashMap::new();
    extra.insert("x-custom-tag".to_string(), "trace-123".to_string());

    let client = bivia::Client::builder()
        .api_key("my-secret-key\n")
        .base_url(format!("http://{addr}"))
        .max_retries(1)
        .default_headers(extra)
        .build();

    let rdy = client.service().ready().await.unwrap();
    assert!(rdy.ready);
    handle.join().unwrap();

    let reqs = captured_reqs.lock().unwrap();
    assert_eq!(reqs.len(), 2, "expected 1 retry after 429");
    let first_lower = reqs[0].to_ascii_lowercase();
    assert!(first_lower.contains("authorization: bearer my-secret-key"));
    assert!(first_lower.contains(&format!("x-a8-client-app: bivia-rust/{}", bivia::VERSION)));
    assert!(first_lower.contains("x-custom-tag: trace-123"));
}
