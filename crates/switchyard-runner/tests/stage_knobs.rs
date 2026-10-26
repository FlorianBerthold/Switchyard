// SPDX-FileCopyrightText: Copyright (c) 2026 NVIDIA CORPORATION & AFFILIATES. All rights reserved.
// SPDX-License-Identifier: Apache-2.0

//! Stage fallback-judge classifier knobs load the way the fork routes them.
//!
//! Upstream rejects a retaining `classify_trigger` and `message_hash_fallback` on
//! a `stage_router` route because its fallback judge retains no verdict. The
//! Sub-Net fork wires an affinity router ahead of that judge, so both knobs take
//! effect and must load. Only `message_hash_fallback` without a retaining trigger
//! stays a load error, and it does so on every route.

use switchyard_runner::Runner;

const CONFIG: &str = r#"
schema_version = 1
[llm_clients.local]
format = "openai_chat"
base_url = "http://127.0.0.1:1/v1"
[targets.fast]
id = "fast-model"
llm_client = "local"
[targets.strong]
id = "strong-model"
llm_client = "local"
[targets.judge]
id = "judge-model"
llm_client = "local"
[routes.stage]
id = "stage"
type = "stage_router"
capable_target = "strong"
efficient_target = "fast"
picker = "efficient_first"
confidence_threshold = 0.5
"#;

const CLASSIFIER: &str = "[routes.stage.classifier]\ntarget = \"judge\"\nbase_threshold = 0.5\n";

fn load_error(config: &str) -> String {
    match Runner::from_toml(config) {
        Ok(_) => panic!("expected a load error for:\n{config}"),
        Err(error) => error.to_string(),
    }
}

#[test]
fn accepts_the_default_classifier_trigger() {
    assert!(Runner::from_toml(&format!("{CONFIG}{CLASSIFIER}")).is_ok());
    let explicit = format!("{CONFIG}{CLASSIFIER}classify_trigger = \"every_request\"\n");
    assert!(Runner::from_toml(&explicit).is_ok());
}

#[test]
fn accepts_classifier_knobs_the_fork_routes() {
    for setting in [
        "classify_trigger = \"user_turn\"\n",
        "classify_trigger = \"new_session\"\n",
        "classify_trigger = \"user_turn\"\nmessage_hash_fallback = true\n",
        "classify_trigger = \"new_session\"\nmessage_hash_fallback = true\n",
    ] {
        let config = format!("{CONFIG}{CLASSIFIER}{setting}");
        assert!(
            Runner::from_toml(&config).is_ok(),
            "{setting}: {config}"
        );
    }
}

#[test]
fn rejects_message_hash_fallback_without_a_retaining_trigger() {
    let config = format!("{CONFIG}{CLASSIFIER}message_hash_fallback = true\n");
    let error = load_error(&config);
    assert!(
        error.contains("message_hash_fallback requires"),
        "{error}"
    );
}
