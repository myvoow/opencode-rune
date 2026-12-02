//! Run with: cargo run --locked -p session-view --example modal-selection
use opencode_kit::model::ModelRef;
use serde_json::{Value, json};
use session_view::pickers::{Effort, Pickers, Selection};

fn main() {
    const ENDPOINT: &str = "fixture.us-west.modal.direct";
    let mut pickers = Pickers::default();
    pickers.load_providers(&json!([
        {"id":"modal","name":"Modal"},
        {"id":"openai","name":"OpenAI"}
    ]));
    pickers.load_models(&json!([
        {"id":ENDPOINT,"providerID":"modal","name":"Fixture endpoint",
         "capabilities":{"tools":true,"input":["text"]},"variants":[{"id":"high"}]},
        {"id":"gpt-fixture","providerID":"openai","name":"OpenAI fixture"}
    ]));
    let modal = &pickers.models[0];
    assert_eq!(modal.key, format!("modal:{ENDPOINT}"));
    assert_eq!(modal.group, "Modal");
    assert!(modal.tools);
    assert_eq!(pickers.models[1].key, "openai:gpt-fixture");

    let selection = Selection {
        model: ModelRef {
            id: modal.id.clone(),
            provider: modal.provider.clone(),
            variant: modal.variants[0].clone(),
        },
        agent: "build".into(),
        effort: Effort::Chosen,
    };
    pickers.pick("draft-a".into(), selection, true);
    let stored = pickers.stored("draft-a").unwrap();
    let on_disk: Value = serde_json::from_slice(&serde_json::to_vec(&stored).unwrap()).unwrap();
    let mut restored = Pickers::default();
    restored.restore("draft-a", &on_disk);
    assert_eq!(restored.stored("draft-a"), Some(stored));
    assert_eq!(restored.stored("draft-b"), None);
    println!("Modal model selection and persistence passed");
}
