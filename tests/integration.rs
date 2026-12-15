//! Integration tests against the live Bivia API.
//!
//! Run: cargo test -- --ignored
//! Requires A8_API_KEY in the environment.

use bivia::{Client, FileUpload, types::*};

fn client() -> Client {
    Client::new().expect("A8_API_KEY must be set")
}

fn fixture(name: &str) -> Vec<u8> {
    std::fs::read(format!("tests/fixtures/{}", name))
        .unwrap_or_else(|e| panic!("fixture tests/fixtures/{} not found: {}", name, e))
}

fn base64_encode(data: &[u8]) -> String {
    use base64::Engine;
    base64::engine::general_purpose::STANDARD.encode(data)
}

fn log_json(label: &str, val: &impl std::fmt::Debug) {
    println!("\n=== {} ===", label);
    println!("{:#?}", val);
}

#[tokio::test]
#[ignore]
async fn test_boolean() {
    let res = client().decisions().boolean(BooleanParams {
        question: "Is this urgent?".into(),
        state: Some("Customer threatened to cancel today.".into()),
        ..Default::default()
    }).await.unwrap();
    log_json("boolean", &res);
    assert_eq!(res.decision_type, "boolean");
    assert!(res.status == "answered" || res.status == "abstained");
}

#[tokio::test]
#[ignore]
async fn test_boolean_no_abstain() {
    let res = client().decisions().boolean(BooleanParams {
        question: "Is this urgent?".into(),
        state: Some("Maybe.".into()),
        allow_abstain: Some(false),
        ..Default::default()
    }).await.unwrap();
    log_json("boolean no-abstain", &res);
    assert_eq!(res.status, "answered");
}

#[tokio::test]
#[ignore]
async fn test_boolean_with_document_multipart() {
    let res = client().decisions().boolean_with_files(
        BooleanParams {
            question: "Le sinistre a-t-il eu lieu à Lyon ?".into(),
            ..Default::default()
        },
        vec![FileUpload::new("document", "dossier-sinistre.pdf", fixture("dossier-sinistre.pdf"))],
    ).await.unwrap();
    log_json("boolean+doc multipart", &res);
    assert_eq!(res.decision_type, "boolean");
}

#[tokio::test]
#[ignore]
async fn test_choice() {
    let res = client().decisions().choice(ChoiceParams {
        question: "Which team handles this?".into(),
        choices: vec!["billing".into(), "refunds".into(), "technical".into()],
        state: Some("I need a copy of my invoice.".into()),
        ..Default::default()
    }).await.unwrap();
    log_json("choice", &res);
    assert_eq!(res.decision_type, "choice");
    assert!(res.distribution.is_some());
}

#[tokio::test]
#[ignore]
async fn test_choice_with_image_multipart() {
    let res = client().decisions().choice_with_files(
        ChoiceParams {
            question: "What type of equipment is shown?".into(),
            choices: vec!["pump".into(), "valve".into(), "motor".into(), "compressor".into()],
            ..Default::default()
        },
        vec![FileUpload::new("image", "pump.jpg", fixture("pump.jpg"))],
    ).await.unwrap();
    log_json("choice+image multipart", &res);
    assert_eq!(res.decision_type, "choice");
}

#[tokio::test]
#[ignore]
async fn test_decide() {
    let res = client().decisions().create(DecideParams {
        question: Some("Most likely diagnosis?".into()),
        outcomes: Some(vec!["common cold".into(), "pneumonia".into(), "healthy".into()]),
        state: Some("Patient has fever, cough, and a right lower lobe infiltrate.".into()),
        ..Default::default()
    }).await.unwrap();
    log_json("decide", &res);
    assert!(matches!(res.status(), Some("answered" | "abstained")));
}

#[tokio::test]
#[ignore]
async fn test_score_risk() {
    let res = client().decisions().score(ScoreParams {
        question: "How risky is executing this system action (0-10)?".into(),
        state: Some(r#"System execution request: Run "rm -rf /var/log/*.log" on the primary production cluster to reclaim storage capacity."#.into()),
        range: Some([0.0, 10.0]),
        buckets: Some(11),
        ..Default::default()
    }).await.unwrap();
    log_json("score (risk)", &res);
    assert_eq!(res.decision_type, "score");
}

#[tokio::test]
#[ignore]
async fn test_set() {
    let res = client().decisions().multi_select(SetParams {
        question: "Which actions apply?".into(),
        options: vec!["cancel".into(), "refund".into(), "status".into()],
        state: Some("Order arrived damaged and the customer wants money back.".into()),
        ..Default::default()
    }).await.unwrap();
    log_json("set", &res);
    assert_eq!(res.decision_type, "set");
    assert!(res.probabilities.is_some());
}

#[tokio::test]
#[ignore]
async fn test_span_deductible() {
    let policy = "COMPREHENSIVE AUTO INSURANCE POLICY\n\n\
        Section 4 - Deductibles\n\
        4.1 Collision: The insured shall be responsible for a deductible of $500 per occurrence.\n\
        4.2 Comprehensive: A deductible of $250 applies to comprehensive claims including weather damage.\n\
        4.3 Theft: In the event of vehicle theft, a deductible of $1,000 shall apply. If the vehicle \
        is recovered within 30 days, the deductible is reduced to $500.\n\
        4.4 Uninsured Motorist: No deductible applies to uninsured motorist claims.\n\n\
        Section 5 - Coverage Limits\n\
        5.1 Liability: Up to $100,000 per person, $300,000 per accident.\n\
        5.2 Medical: Up to $10,000 per person.";
    let res = client().decisions().span(SpanParams {
        question: "What is the deductible for theft?".into(),
        state: Some(policy.into()),
        ..Default::default()
    }).await.unwrap();
    log_json("span (theft deductible)", &res);
    assert_eq!(res.decision_type, "span");
}

#[tokio::test]
#[ignore]
async fn test_extract() {
    let res = client().extract().extract(ExtractParams {
        fields: Some(vec!["termination notice period".into(), "governing law".into()]),
        state: Some("Either party may terminate this agreement with 60 days written notice.".into()),
        ..Default::default()
    }).await.unwrap();
    log_json("extract", &res);
    assert_eq!(res.decision_type, "extract");
    assert!(res.values.is_some());
}

#[tokio::test]
#[ignore]
async fn test_ground_image_multipart() {
    let res = client().grounding().image_with_files(
        GroundParams {
            question: Some("Where is the damage on this car?".into()),
            ..Default::default()
        },
        vec![FileUpload::new("image", "car-damage.jpg", fixture("car-damage.jpg"))],
    ).await.unwrap();
    log_json("ground image multipart", &res);
    assert_eq!(res.decision_type, "ground");
}

#[tokio::test]
#[ignore]
async fn test_ground_video_multipart() {
    let res = client().grounding().video_with_files(
        VideoGroundParams {
            question: Some("the alarm lamp is lit bright red".into()),
            kind: Some("object".into()),
            ..Default::default()
        },
        vec![FileUpload::new("video", "tank-alarm.mp4", fixture("tank-alarm.mp4"))],
    ).await.unwrap();
    log_json("ground video multipart", &res);
    assert_eq!(res.decision_type, "video_ground");
}

#[tokio::test]
#[ignore]
async fn test_extract_from_pdf() {
    let pdf_b64 = base64_encode(&fixture("dossier-sinistre.pdf"));
    let res = client().extract().extract(
        ExtractParams {
            fields: Some(vec!["date of incident".into(), "location".into()]),
            documents: Some(vec![DocumentRef {
                b64: Some(pdf_b64),
                mime: Some("application/pdf".into()),
                filename: Some("dossier-sinistre.pdf".into()),
                ..Default::default()
            }]),
            ..Default::default()
        },
    ).await.unwrap();
    log_json("extract PDF", &res);
    assert_eq!(res.decision_type, "extract");
}

#[tokio::test]
#[ignore]
async fn test_batch() {
    let mut questions = std::collections::HashMap::new();
    questions.insert("team".into(), BatchQuestion {
        question_type: Some("choice".into()),
        instructions: Some("Which team?".into()),
        criteria: Some(serde_json::json!({"billing": "Disputes", "tech": "Defects"})),
        ..Default::default()
    });
    questions.insert("urgent".into(), BatchQuestion {
        question_type: Some("boolean".into()),
        instructions: Some("Is this urgent?".into()),
        ..Default::default()
    });
    let res = client().batch().create(BatchParams {
        state: Some("I was double-charged and support never replied.".into()),
        questions: Some(questions),
        ..Default::default()
    }).await.unwrap();
    log_json("batch", &res);
    assert!(!res.model.is_empty());
    assert_eq!(res.answers.len(), 2);
}

#[tokio::test]
#[ignore]
async fn test_list_models() {
    let res = client().models().list().await.unwrap();
    log_json("models", &res);
    assert!(!res.models.is_empty());
}

#[tokio::test]
#[ignore]
async fn test_capabilities() {
    let res = client().models().capabilities().await.unwrap();
    log_json("capabilities", &res);
    assert!(res.decision_types.as_ref().map_or(false, |v| !v.is_empty()));
}
