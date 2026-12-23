//! `langfuse api …` against a mock server: the request sent and the output.

mod common;

use common::{api, api_with, body_json, json, query_pairs, single_request};
use langfuse_rust_cli::Exit;
use serde_json::json;
use wiremock::matchers::{header, method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

fn pairs(list: &[(&str, &str)]) -> Vec<(String, String)> {
    list.iter()
        .map(|(k, v)| (k.to_string(), v.to_string()))
        .collect()
}

#[tokio::test]
async fn list_sends_the_sdk_query_and_prints_pretty_json() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api/public/v2/prompts"))
        .and(header(
            "authorization",
            "Basic cGstbGYtdGVzdDpzay1sZi10ZXN0",
        ))
        .and(header("x-langfuse-sdk-name", "rust"))
        .respond_with(json(
            200,
            json!({"data": [{"name": "a"}], "meta": {"page": 1, "totalPages": 1}}),
        ))
        .mount(&server)
        .await;
    let output = api(
        &server,
        &[
            "api",
            "prompts-v2",
            "list",
            "--limit",
            "5",
            "--from-updated-at",
            "2026-11-01T00:00:00Z",
            "--label",
            "production",
        ],
    )
    .await;
    assert_eq!(output.exit, Exit::Success, "{output:?}");
    assert_eq!(
        output.stdout,
        "{\n  \"data\": [\n    {\n      \"name\": \"a\"\n    }\n  ],\n  \"meta\": {\n    \"page\": 1,\n    \"totalPages\": 1\n  }\n}\n"
    );
    let request = single_request(&server).await;
    assert_eq!(
        query_pairs(&request),
        pairs(&[
            ("label", "production"),
            ("limit", "5"),
            ("fromUpdatedAt", "2026-11-01T00:00:00Z")
        ])
    );
    assert!(
        request
            .headers
            .get("user-agent")
            .unwrap()
            .to_str()
            .unwrap()
            .starts_with("langfuse-rust-cli/")
    );
}

#[tokio::test]
async fn json_envelope_has_status_and_headers() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .respond_with(
            json(200, json!({"status": "OK", "version": "4.78.0"}))
                .insert_header("x-request-id", "r1"),
        )
        .mount(&server)
        .await;
    let output = api(&server, &["--json", "api", "health", "get"]).await;
    let envelope = output.json();
    assert_eq!(envelope["status"], 200);
    assert_eq!(envelope["headers"]["x-request-id"], "r1");
    assert_eq!(envelope["body"]["version"], "4.78.0");
    assert!(output.stdout.ends_with("}\n") && output.stdout.lines().count() == 1);
}

#[tokio::test]
async fn path_parameters_are_encoded_and_booleans_are_tri_state() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .respond_with(json(200, json!({})))
        .mount(&server)
        .await;
    api(
        &server,
        &[
            "api",
            "prompts",
            "get",
            "folder/my prompt",
            "--no-resolve",
            "--prompt-version",
            "3",
        ],
    )
    .await;
    let request = single_request(&server).await;
    assert_eq!(
        request.url.path(),
        "/api/public/v2/prompts/folder%2Fmy%20prompt"
    );
    assert_eq!(
        query_pairs(&request),
        pairs(&[("version", "3"), ("resolve", "false")])
    );

    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .respond_with(json(200, json!({})))
        .mount(&server)
        .await;
    api(&server, &["api", "prompts", "get", "p", "--resolve"]).await;
    assert_eq!(
        query_pairs(&single_request(&server).await),
        pairs(&[("resolve", "true")])
    );

    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .respond_with(json(200, json!({})))
        .mount(&server)
        .await;
    api(&server, &["api", "prompts", "get", "p", "--resolve=false"]).await;
    assert_eq!(
        query_pairs(&single_request(&server).await),
        pairs(&[("resolve", "false")])
    );
}

#[tokio::test]
async fn repeated_query_parameters_are_kept() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .respond_with(json(200, json!({"data": [], "meta": {}})))
        .mount(&server)
        .await;
    let output = api(
        &server,
        &[
            "api",
            "observations-v2",
            "list",
            "--environment",
            "prod",
            "--environment",
            "dev",
            "--type",
            "GENERATION",
            "--level",
            "ERROR",
        ],
    )
    .await;
    assert_eq!(output.exit, Exit::Success, "{output:?}");
    let request = single_request(&server).await;
    assert_eq!(request.url.path(), "/api/public/v2/observations");
    assert_eq!(
        query_pairs(&request),
        pairs(&[
            ("type", "GENERATION"),
            ("level", "ERROR"),
            ("environment", "prod"),
            ("environment", "dev")
        ])
    );
}

#[tokio::test]
async fn union_bodies_from_field_flags() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .respond_with(json(200, json!({"ok": true})))
        .mount(&server)
        .await;
    let output = api(
        &server,
        &[
            "api",
            "prompts",
            "create",
            "--type",
            "text",
            "--name",
            "greeting",
            "--prompt",
            "Hello {{name}}",
            "--labels",
            "production",
            "--tags",
            r#"["a","b"]"#,
            "--config",
            r#"{"temperature":0}"#,
        ],
    )
    .await;
    assert_eq!(output.exit, Exit::Success, "{output:?}");
    assert_eq!(
        body_json(&single_request(&server).await),
        json!({"type": "text", "name": "greeting", "prompt": "Hello {{name}}", "config": {"temperature": 0}, "labels": ["production"], "tags": ["a", "b"]})
    );

    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .respond_with(json(200, json!({})))
        .mount(&server)
        .await;
    api(
        &server,
        &[
            "api",
            "prompts",
            "create",
            "--type",
            "chat",
            "--name",
            "support",
            "--prompt",
            r#"{"role":"system","content":"be nice"}"#,
            "--prompt",
            r#"[{"role":"user","content":"{{q}}"}]"#,
        ],
    )
    .await;
    assert_eq!(
        body_json(&single_request(&server).await),
        json!({"type": "chat", "name": "support", "prompt": [{"role": "system", "content": "be nice"}, {"role": "user", "content": "{{q}}"}]})
    );

    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .respond_with(json(200, json!({})))
        .mount(&server)
        .await;
    api(
        &server,
        &[
            "api",
            "evaluators",
            "create",
            "--type",
            "code",
            "--name",
            "len",
            "--source-code",
            "return 1",
            "--source-code-language",
            "PYTHON",
        ],
    )
    .await;
    assert_eq!(
        body_json(&single_request(&server).await),
        json!({"name": "len", "type": "code", "sourceCode": "return 1", "sourceCodeLanguage": "PYTHON"})
    );
}

#[tokio::test]
async fn union_usage_errors() {
    let server = MockServer::start().await;
    for args in [
        vec!["api", "prompts", "create", "--name", "x", "--prompt", "y"],
        vec![
            "api", "prompts", "create", "--type", "text", "--name", "x", "--prompt", "a",
            "--prompt", "b",
        ],
        vec![
            "api", "prompts", "create", "--type", "chat", "--name", "x", "--prompt", "not json",
        ],
        vec![
            "api",
            "prompts",
            "create",
            "--type",
            "chat",
            "--name",
            "x",
            "--prompt",
            r#"{"no":"role"}"#,
        ],
        vec![
            "api",
            "prompts",
            "create",
            "--name",
            "x",
            "--body-json",
            "{}",
        ],
        vec![
            "api",
            "evaluators",
            "create",
            "--type",
            "code",
            "--name",
            "x",
        ],
        vec!["api", "scores", "create"],
    ] {
        let output = api(&server, &args).await;
        assert_eq!(output.exit, Exit::Usage, "{args:?}: {output:?}");
    }
    assert!(server.received_requests().await.unwrap().is_empty());
}

#[tokio::test]
async fn json_body_channels_are_sent_unchanged() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .respond_with(json(207, json!({"accepted": 1, "rejected": 1})))
        .mount(&server)
        .await;
    let body = r#"[{"name":"accuracy","value":0.9,"traceId":"t1"},{"name":"x","value":"y"}]"#;
    let output = api(&server, &["api", "scores", "create", "--json-body", body]).await;
    assert_eq!(output.exit, Exit::Success, "{output:?}");
    let request = single_request(&server).await;
    assert_eq!(request.url.path(), "/api/public/scores");
    assert_eq!(
        body_json(&request),
        serde_json::from_str::<serde_json::Value>(body).unwrap()
    );

    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .respond_with(json(200, json!({})))
        .mount(&server)
        .await;
    let output = api_with(
        &server,
        br#"{"name":"qa","description":"pairs"}"#,
        &["api", "datasets", "create", "--body-file", "-"],
    )
    .await;
    assert_eq!(output.exit, Exit::Success, "{output:?}");
    assert_eq!(
        body_json(&single_request(&server).await),
        json!({"name": "qa", "description": "pairs"})
    );

    let output = api_with(
        &server,
        b"{",
        &["api", "datasets", "create", "--body-file", "-"],
    )
    .await;
    assert_eq!(output.exit, Exit::Local);
    let output = api(
        &server,
        &[
            "api",
            "datasets",
            "create",
            "--body-file",
            "/nonexistent/body.json",
        ],
    )
    .await;
    assert_eq!(output.exit, Exit::Local);
    assert!(
        output
            .stderr
            .starts_with("Cannot read body file /nonexistent/body.json")
    );
}

#[tokio::test]
async fn field_flags_use_the_wire_names() {
    let cases: Vec<(Vec<&str>, &str, &str, serde_json::Value)> = vec![
        (
            vec![
                "api",
                "llm-connections",
                "upsert",
                "--provider",
                "gw",
                "--adapter",
                "openai",
                "--provider-secret-key",
                "sk",
                "--base-url",
                "https://gw",
                "--custom-models",
                "m1",
                "--no-with-default-models",
            ],
            "PUT",
            "/api/public/llm-connections",
            json!({"provider": "gw", "adapter": "openai", "secretKey": "sk", "baseURL": "https://gw", "customModels": ["m1"], "withDefaultModels": false}),
        ),
        (
            vec![
                "api",
                "projects",
                "create-api-key",
                "p1",
                "--predefined-public-key",
                "pk-lf-x",
                "--predefined-secret-key",
                "sk-lf-x",
                "--name",
                "ci",
            ],
            "POST",
            "/api/public/projects/p1/apiKeys",
            json!({"name": "ci", "publicKey": "pk-lf-x", "secretKey": "sk-lf-x"}),
        ),
        (
            vec![
                "api",
                "annotation-queues",
                "create-item",
                "q1",
                "--object-id",
                "t1",
                "--object-type",
                "TRACE",
            ],
            "POST",
            "/api/public/annotation-queues/q1/items",
            json!({"objectId": "t1", "objectType": "TRACE"}),
        ),
        (
            vec![
                "api",
                "comments",
                "create",
                "--project-id",
                "p",
                "--object-type",
                "trace",
                "--object-id",
                "t",
                "--content",
                "hi",
            ],
            "POST",
            "/api/public/comments",
            json!({"projectId": "p", "objectType": "trace", "objectId": "t", "content": "hi"}),
        ),
        (
            vec![
                "api",
                "trace",
                "delete-many",
                "--trace-ids",
                "a",
                "--trace-id",
                "b",
            ],
            "DELETE",
            "/api/public/traces",
            json!({"traceIds": ["a", "b"]}),
        ),
        (
            vec![
                "api",
                "prompt-version",
                "update-version",
                "folder/p",
                "2",
                "--new-labels",
                "production",
            ],
            "PATCH",
            "/api/public/v2/prompts/folder%2Fp/versions/2",
            json!({"newLabels": ["production"]}),
        ),
        (
            vec![
                "api",
                "score-configs",
                "create",
                "--name",
                "q",
                "--data-type",
                "CATEGORICAL",
                "--categories",
                r#"[{"label":"good","value":1}]"#,
            ],
            "POST",
            "/api/public/score-configs",
            json!({"name": "q", "dataType": "CATEGORICAL", "categories": [{"value": 1.0, "label": "good"}]}),
        ),
        (
            vec![
                "api",
                "organizations",
                "update-membership",
                "--user-id",
                "u",
                "--role",
                "VIEWER",
            ],
            "PUT",
            "/api/public/organizations/memberships",
            json!({"userId": "u", "role": "VIEWER"}),
        ),
        (
            vec![
                "api",
                "skills",
                "create",
                "--files",
                r#"{"path":"SKILL.md","content":"x"}"#,
                "--commit-message",
                "m",
            ],
            "POST",
            "/api/public/skills",
            json!({"files": [{"path": "SKILL.md", "content": "x"}], "commitMessage": "m"}),
        ),
        (
            vec![
                "api",
                "evaluation-rules",
                "create",
                "--name",
                "r",
                "--enabled",
                "--evaluator-assignments",
                r#"{"evaluatorId":"e"}"#,
                "--sampling",
                "0.5",
            ],
            "POST",
            "/api/public/v2/evaluation-rules",
            json!({"name": "r", "enabled": true, "sampling": 0.5, "evaluatorAssignments": [{"evaluatorId": "e"}]}),
        ),
    ];
    for (args, expected_method, expected_path, expected_body) in cases {
        let server = MockServer::start().await;
        Mock::given(method(expected_method))
            .respond_with(json(200, json!({})))
            .mount(&server)
            .await;
        let output = api(&server, &args).await;
        assert_eq!(output.exit, Exit::Success, "{args:?}: {output:?}");
        let request = single_request(&server).await;
        assert_eq!(request.url.path(), expected_path, "{args:?}");
        assert_eq!(body_json(&request), expected_body, "{args:?}");
    }
}

#[tokio::test]
async fn no_content_responses_print_nothing() {
    let server = MockServer::start().await;
    Mock::given(method("DELETE"))
        .and(path("/api/public/v2/prompts/p"))
        .respond_with(ResponseTemplate::new(204))
        .mount(&server)
        .await;
    let output = api(
        &server,
        &["api", "prompts", "delete", "p", "--label", "staging"],
    )
    .await;
    assert_eq!(output.exit, Exit::Success, "{output:?}");
    assert_eq!(output.stdout, "");
    assert_eq!(
        query_pairs(&single_request(&server).await),
        pairs(&[("label", "staging")])
    );
}

#[tokio::test]
async fn http_errors_print_the_body_with_exit_5() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .respond_with(json(
            404,
            json!({"message": "Prompt not found", "error": "LangfuseNotFoundError"}),
        ))
        .mount(&server)
        .await;
    let output = api(&server, &["api", "prompts", "get", "missing"]).await;
    assert_eq!(output.exit, Exit::Http);
    assert_eq!(output.json()["message"], "Prompt not found");

    let output = api(&server, &["--json", "api", "prompts", "get", "missing"]).await;
    assert_eq!(output.exit, Exit::Http);
    assert_eq!(output.json()["status"], 404);
    assert_eq!(output.json()["body"]["error"], "LangfuseNotFoundError");
}

#[tokio::test]
async fn invalid_2xx_responses_are_exit_7() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .respond_with(ResponseTemplate::new(200).set_body_string("<html>"))
        .mount(&server)
        .await;
    let output = api(&server, &["api", "health", "get"]).await;
    assert_eq!(output.exit, Exit::Response, "{output:?}");
}

#[tokio::test]
async fn unreachable_hosts_are_exit_4() {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    drop(listener);
    let host = format!("http://127.0.0.1:{port}");
    let output = common::run(&[
        "--host",
        &host,
        "--public-key",
        "pk",
        "--secret-key",
        "sk",
        "--max-retries",
        "0",
        "api",
        "prompts",
        "list",
    ])
    .await;
    assert_eq!(output.exit, Exit::Network, "{output:?}");
    assert!(
        output
            .stderr
            .starts_with(&format!("GET {host}/api/public/v3/prompts failed: ")),
        "{}",
        output.stderr
    );
}

#[tokio::test]
async fn rate_limits_are_retried() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .respond_with(ResponseTemplate::new(429).insert_header("retry-after", "0"))
        .up_to_n_times(1)
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .respond_with(json(200, json!({"data": []})))
        .mount(&server)
        .await;
    let mut args = common::connection(&server);
    args.retain(|arg| arg != "--max-retries" && arg != "0");
    let mut all: Vec<&str> = args.iter().map(String::as_str).collect();
    all.extend(["--max-retries", "1", "api", "models", "list"]);
    let output = common::run(&all).await;
    assert_eq!(output.exit, Exit::Success, "{output:?}");
    assert_eq!(server.received_requests().await.unwrap().len(), 2);
}

#[tokio::test]
async fn otel_export_sends_the_ingestion_version_header() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/api/public/otel/v1/traces"))
        .and(header("x-langfuse-ingestion-version", "4"))
        .respond_with(json(200, json!({})))
        .mount(&server)
        .await;
    let output = api(
        &server,
        &[
            "api",
            "opentelemetry",
            "export-traces",
            "--body-json",
            r#"{"resourceSpans":[]}"#,
        ],
    )
    .await;
    assert_eq!(output.exit, Exit::Success, "{output:?}");
}

#[tokio::test]
async fn aliases_reach_the_same_operations() {
    for (args, expected_path) in [
        (vec!["api", "scores-v3", "list"], "/api/public/v3/scores"),
        (
            vec!["api", "datasets-v2", "get", "qa"],
            "/api/public/v2/datasets/qa",
        ),
        (
            vec!["api", "llm-connections", "list-llm-connections"],
            "/api/public/organizations/llm-connections",
        ),
        (
            vec!["api", "blob-storage-integrations", "list-blob-storage"],
            "/api/public/integrations/blob-storage",
        ),
        (
            vec![
                "api",
                "metrics-v2",
                "get",
                "--query",
                r#"{"view":"observations"}"#,
            ],
            "/api/public/v2/metrics",
        ),
        (
            vec![
                "api",
                "skills",
                "list-content",
                "--sha256-hashes",
                "a+b/c=,d=",
            ],
            "/api/public/skills/files/content",
        ),
    ] {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .respond_with(json(200, json!({})))
            .mount(&server)
            .await;
        let output = api(&server, &args).await;
        assert_eq!(output.exit, Exit::Success, "{args:?}: {output:?}");
        let request = single_request(&server).await;
        assert_eq!(request.url.path(), expected_path, "{args:?}");
        if args[1] == "skills" {
            assert_eq!(
                request.url.query(),
                Some("sha256Hashes=a%2Bb%2Fc%3D%2Cd%3D")
            );
        }
    }
}

#[tokio::test]
async fn output_file_table_and_ndjson() {
    let server = MockServer::start().await;
    let body = json!({"data": [{"id": "1", "name": "alpha", "labels": ["production"]}, {"id": "2", "name": "beta", "labels": []}], "meta": {"page": 1}});
    Mock::given(method("GET"))
        .respond_with(json(200, body.clone()))
        .mount(&server)
        .await;

    let (_dir, root) = common::temp_dir();
    let file = root.join("out.json");
    let output = api(
        &server,
        &["api", "prompts", "list", "--output", file.to_str().unwrap()],
    )
    .await;
    assert_eq!(output.exit, Exit::Success);
    assert_eq!(output.stdout, "");
    assert_eq!(
        std::fs::read_to_string(&file).unwrap(),
        serde_json::to_string_pretty(&body).unwrap()
    );

    let output = api(
        &server,
        &[
            "api",
            "prompts",
            "list",
            "--format",
            "table",
            "--columns",
            "name,labels",
        ],
    )
    .await;
    assert_eq!(output.exit, Exit::Success);
    assert!(
        output.stdout.contains("alpha") && output.stdout.contains("production"),
        "{}",
        output.stdout
    );
    assert!(!output.stdout.contains('\x1b'));

    let output = api(&server, &["api", "prompts", "list", "--format", "ndjson"]).await;
    assert_eq!(
        output.stdout,
        "{\"id\":\"1\",\"name\":\"alpha\",\"labels\":[\"production\"]}\n{\"id\":\"2\",\"name\":\"beta\",\"labels\":[]}\n"
    );

    let output = api(&server, &["api", "prompts", "list", "--columns", "name"]).await;
    assert_eq!(output.exit, Exit::Usage);
}

#[tokio::test]
async fn curl_preview_sends_nothing() {
    let server = MockServer::start().await;
    let output = api(
        &server,
        &[
            "api", "prompts", "create", "--type", "text", "--name", "a", "--prompt", "it's",
            "--curl",
        ],
    )
    .await;
    assert_eq!(output.exit, Exit::Success);
    assert!(output.stdout.starts_with(&format!("curl --request POST {}/api/public/v2/prompts --header 'accept: application/json' --header 'authorization: Basic <redacted>'", server.uri())), "{}", output.stdout);
    assert!(
        output
            .stdout
            .trim_end()
            .ends_with(r#"--data '{"type":"text","name":"a","prompt":"it'"'"'s"}'"#),
        "{}",
        output.stdout
    );
    assert!(server.received_requests().await.unwrap().is_empty());
    assert_eq!(
        api(&server, &["api", "prompts", "list", "--all", "--curl"])
            .await
            .exit,
        Exit::Usage
    );
}

#[cfg(feature = "unstable")]
#[tokio::test]
async fn unstable_placements() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .respond_with(json(200, json!({})))
        .mount(&server)
        .await;
    let output = api(
        &server,
        &[
            "api",
            "unstable-dashboards",
            "add-placement",
            "d1",
            "--type",
            "widget",
            "--widget-id",
            "w1",
            "--width",
            "12",
        ],
    )
    .await;
    assert_eq!(output.exit, Exit::Success, "{output:?}");
    let request = single_request(&server).await;
    assert_eq!(
        request.url.path(),
        "/api/public/unstable/dashboards/d1/placements"
    );
    assert_eq!(
        body_json(&request),
        json!({"type": "widget", "widgetId": "w1", "width": 12})
    );
    assert_eq!(
        api(
            &server,
            &[
                "api",
                "unstable-dashboards",
                "add-placement",
                "d1",
                "--type",
                "preset"
            ]
        )
        .await
        .exit,
        Exit::Usage
    );
}

/// Flags whose values are an SDK enum: listed by clap, sent as the wire name.
#[tokio::test]
async fn enum_flags_are_checked_by_clap_and_sent_as_wire_names() {
    let server = MockServer::start().await;
    Mock::given(wiremock::matchers::any())
        .respond_with(json(200, json!({})))
        .mount(&server)
        .await;

    let output = api(
        &server,
        &[
            "api",
            "annotation-queues",
            "create-item",
            "q1",
            "--object-id",
            "t1",
            "--object-type",
            "TRACE",
            "--status",
            "COMPLETED",
        ],
    )
    .await;
    assert_eq!(output.exit, Exit::Success, "{output:?}");
    let output = api(
        &server,
        &[
            "api",
            "annotation-queues",
            "update-item",
            "q1",
            "i1",
            "--status",
            "PENDING",
        ],
    )
    .await;
    assert_eq!(output.exit, Exit::Success, "{output:?}");
    let output = api(
        &server,
        &[
            "api",
            "annotation-queues",
            "list-items",
            "q1",
            "--status",
            "PENDING",
        ],
    )
    .await;
    assert_eq!(output.exit, Exit::Success, "{output:?}");
    let output = api(
        &server,
        &[
            "api",
            "score-configs",
            "create",
            "--name",
            "quality",
            "--data-type",
            "NUMERIC",
        ],
    )
    .await;
    assert_eq!(output.exit, Exit::Success, "{output:?}");
    let output = api(
        &server,
        &[
            "api",
            "organizations",
            "update-membership",
            "--user-id",
            "u1",
            "--role",
            "ADMIN",
        ],
    )
    .await;
    assert_eq!(output.exit, Exit::Success, "{output:?}");

    let requests = server.received_requests().await.unwrap();
    assert_eq!(requests.len(), 5);
    assert_eq!(
        body_json(&requests[0]),
        json!({"objectId": "t1", "objectType": "TRACE", "status": "COMPLETED"})
    );
    assert_eq!(body_json(&requests[1]), json!({"status": "PENDING"}));
    assert_eq!(query_pairs(&requests[2]), pairs(&[("status", "PENDING")]));
    assert_eq!(
        body_json(&requests[3]),
        json!({"name": "quality", "dataType": "NUMERIC"})
    );
    assert_eq!(
        body_json(&requests[4]),
        json!({"userId": "u1", "role": "ADMIN"})
    );

    // A value outside the list is a usage error that names the list.
    for args in [
        vec![
            "api",
            "annotation-queues",
            "list-items",
            "q1",
            "--status",
            "DONE",
        ],
        vec![
            "api",
            "organizations",
            "update-membership",
            "--user-id",
            "u1",
            "--role",
            "admin",
        ],
        vec![
            "api",
            "score-configs",
            "create",
            "--name",
            "n",
            "--data-type",
            "CORRECTION",
        ],
    ] {
        let output = api(&server, &args).await;
        assert_eq!(output.exit, Exit::Usage, "{args:?}");
        assert!(
            output.stderr.contains("possible values:"),
            "{}",
            output.stderr
        );
    }
    assert_eq!(server.received_requests().await.unwrap().len(), 5);
}

/// The request a command sends to a server that answers every request with
/// `{}` (the command must succeed and send exactly one request).
async fn sent(args: &[&str]) -> wiremock::Request {
    let server = MockServer::start().await;
    Mock::given(wiremock::matchers::any())
        .respond_with(json(200, json!({})))
        .mount(&server)
        .await;
    let output = api(&server, args).await;
    assert_eq!(output.exit, Exit::Success, "{args:?}: {output:?}");
    single_request(&server).await
}

/// `prompts list` is the v3 cursor list; `prompts-v2 list` the deprecated v2 one.
#[tokio::test]
async fn prompts_list_is_the_v3_list() {
    for resource in ["prompts", "prompts-v3"] {
        let request = sent(&[
            "api",
            resource,
            "list",
            "--name",
            "greeting",
            "--version",
            "3",
            "--cursor",
            "c1",
            "--limit",
            "2",
        ])
        .await;
        assert_eq!(request.url.path(), "/api/public/v3/prompts", "{resource}");
        assert_eq!(
            query_pairs(&request),
            pairs(&[
                ("name", "greeting"),
                ("version", "3"),
                ("cursor", "c1"),
                ("limit", "2")
            ])
        );
    }
    let request = sent(&["api", "prompts-v2", "list", "--page", "2"]).await;
    assert_eq!(request.url.path(), "/api/public/v2/prompts");
    assert_eq!(query_pairs(&request), pairs(&[("page", "2")]));
    // The other actions of prompts-v2 are aliases of the prompts ones.
    let request = sent(&["api", "prompts-v2", "get", "greeting"]).await;
    assert_eq!(request.url.path(), "/api/public/v2/prompts/greeting");
}

/// `--target` of `evaluation-rules list` (query) and `create` (body).
#[tokio::test]
async fn evaluation_rules_target() {
    for resource in ["evaluation-rules", "evaluation-rules-v2"] {
        let request = sent(&[
            "api",
            resource,
            "list",
            "--target",
            "legacy_trace",
            "--limit",
            "5",
        ])
        .await;
        assert_eq!(request.url.path(), "/api/public/v2/evaluation-rules");
        assert_eq!(
            query_pairs(&request),
            pairs(&[("limit", "5"), ("target", "legacy_trace")])
        );
    }
    let request = sent(&[
        "api",
        "evaluation-rules",
        "create",
        "--name",
        "conversations",
        "--target",
        "trace",
        "--enabled=false",
    ])
    .await;
    assert_eq!(
        body_json(&request),
        json!({"name": "conversations", "enabled": false, "target": "trace", "evaluatorAssignments": []})
    );

    let server = MockServer::start().await;
    for args in [
        // Legacy rules cannot be created, and other values are not targets.
        &[
            "api",
            "evaluation-rules",
            "create",
            "--name",
            "r",
            "--enabled=false",
            "--target",
            "legacy_trace",
        ][..],
        &[
            "api",
            "evaluation-rules",
            "list",
            "--target",
            "observations",
        ],
        // The target is a body field: it conflicts with a whole body.
        &[
            "api",
            "evaluation-rules",
            "create",
            "--target",
            "trace",
            "--body-json",
            "{}",
        ],
        // The target cannot be changed after creation.
        &[
            "api",
            "evaluation-rules",
            "update",
            "r1",
            "--target",
            "trace",
        ],
    ] {
        let output = api(&server, args).await;
        assert_eq!(output.exit, Exit::Usage, "{args:?}: {output:?}");
    }
    assert!(server.received_requests().await.unwrap().is_empty());
}

#[tokio::test]
async fn models_list_sends_the_scope() {
    let request = sent(&[
        "api",
        "models",
        "list",
        "--scope",
        "ORGANIZATION",
        "--limit",
        "5",
    ])
    .await;
    assert_eq!(request.url.path(), "/api/public/models");
    assert_eq!(
        query_pairs(&request),
        pairs(&[("limit", "5"), ("scope", "ORGANIZATION")])
    );
    let server = MockServer::start().await;
    let output = api(
        &server,
        &["api", "models", "list", "--scope", "organization"],
    )
    .await;
    assert_eq!(output.exit, Exit::Usage, "{output:?}");
}

#[tokio::test]
async fn organization_models() {
    let request = sent(&[
        "api",
        "organizations",
        "list-models",
        "--scope",
        "ALL",
        "--search",
        "gpt",
    ])
    .await;
    assert_eq!(request.url.path(), "/api/public/organizations/models");
    assert_eq!(
        query_pairs(&request),
        pairs(&[("scope", "ALL"), ("search", "gpt")])
    );

    let body = json!({"modelName": "my-llm", "matchPattern": "(?i)^my-llm$", "pricingTiers": []});
    for resource in ["organizations", "organization-models"] {
        let request = sent(&["api", resource, "upsert", "--body-json", &body.to_string()]).await;
        assert_eq!(request.method.as_str(), "PUT");
        assert_eq!(request.url.path(), "/api/public/organizations/models");
        assert_eq!(body_json(&request), body);

        let request = sent(&["api", resource, "get-model", "m/1"]).await;
        assert_eq!(request.method.as_str(), "GET");
        assert_eq!(request.url.path(), "/api/public/organizations/models/m%2F1");

        let request = sent(&["api", resource, "delete-model", "m1"]).await;
        assert_eq!(request.method.as_str(), "DELETE");
        assert_eq!(request.url.path(), "/api/public/organizations/models/m1");
    }
}

#[tokio::test]
async fn scim_users_and_groups() {
    let body = json!({"schemas": ["urn:ietf:params:scim:schemas:core:2.0:User"], "active": true});
    let request = sent(&[
        "api",
        "scim",
        "replace-user",
        "u1",
        "--body-json",
        &body.to_string(),
    ])
    .await;
    assert_eq!(request.method.as_str(), "PUT");
    assert_eq!(request.url.path(), "/api/public/scim/Users/u1");
    assert_eq!(body_json(&request), body);

    let request = sent(&[
        "api",
        "scim",
        "list-groups",
        "--filter",
        "displayName eq \"Eng\"",
        "--count",
        "10",
        "--excluded-attributes",
        "members",
    ])
    .await;
    assert_eq!(request.url.path(), "/api/public/scim/Groups");
    assert_eq!(
        query_pairs(&request),
        pairs(&[
            ("filter", "displayName eq \"Eng\""),
            ("count", "10"),
            ("excludedAttributes", "members")
        ])
    );

    let request = sent(&[
        "api",
        "scim",
        "get-group",
        "g1",
        "--excluded-attributes",
        "members",
    ])
    .await;
    assert_eq!(request.url.path(), "/api/public/scim/Groups/g1");
    assert_eq!(
        query_pairs(&request),
        pairs(&[("excludedAttributes", "members")])
    );

    let patch = json!({
        "schemas": ["urn:ietf:params:scim:api:messages:2.0:PatchOp"],
        "Operations": [{"op": "add", "path": "members", "value": [{"value": "u1"}]}]
    });
    let request = sent(&[
        "api",
        "scim",
        "update-group",
        "g1",
        "--excluded-attributes",
        "members",
        "--body-json",
        &patch.to_string(),
    ])
    .await;
    assert_eq!(request.method.as_str(), "PATCH");
    assert_eq!(request.url.path(), "/api/public/scim/Groups/g1");
    assert_eq!(
        query_pairs(&request),
        pairs(&[("excludedAttributes", "members")])
    );
    assert_eq!(body_json(&request), patch);

    let group = json!({"displayName": "Eng", "members": []});
    for (action, method_name) in [("create-group", "POST"), ("replace-group", "PUT")] {
        let mut args = vec!["api", "scim", action];
        if action == "replace-group" {
            args.push("g1");
        }
        let group_text = group.to_string();
        args.extend(["--body-json", group_text.as_str()]);
        let request = sent(&args).await;
        assert_eq!(request.method.as_str(), method_name, "{action}");
        assert_eq!(body_json(&request), group, "{action}");
    }

    let request = sent(&["api", "scim", "delete-group", "g1"]).await;
    assert_eq!(request.method.as_str(), "DELETE");
    assert_eq!(request.url.path(), "/api/public/scim/Groups/g1");
}

/// The server answers a PATCH that removes the user, and a DELETE, with 204
/// and no body, although the spec declares a JSON response.
#[tokio::test]
async fn scim_204_responses_print_nothing() {
    let server = MockServer::start().await;
    Mock::given(method("PATCH"))
        .and(path("/api/public/scim/Users/u1"))
        .respond_with(ResponseTemplate::new(204))
        .mount(&server)
        .await;
    Mock::given(method("DELETE"))
        .and(path("/api/public/scim/Users/u1"))
        .respond_with(ResponseTemplate::new(204))
        .mount(&server)
        .await;
    let patch = json!({
        "schemas": ["urn:ietf:params:scim:api:messages:2.0:PatchOp"],
        "Operations": [{"op": "replace", "path": "active", "value": false}]
    })
    .to_string();
    let output = api(
        &server,
        &["api", "scim", "update-user", "u1", "--body-json", &patch],
    )
    .await;
    assert_eq!(output.exit, Exit::Success, "{output:?}");
    assert_eq!(output.stdout, "");

    let output = api(&server, &["api", "scim", "delete-user", "u1"]).await;
    assert_eq!(output.exit, Exit::Success, "{output:?}");
    assert_eq!(output.stdout, "");

    let output = api(&server, &["--json", "api", "scim", "delete-user", "u1"]).await;
    assert_eq!(output.exit, Exit::Success, "{output:?}");
    assert_eq!(output.json()["status"], 204, "{output:?}");
}

#[cfg(feature = "unstable")]
#[tokio::test]
async fn unstable_topic_queries() {
    let request = sent(&[
        "api",
        "unstable-topic-maps",
        "list",
        "--kind",
        "snapshot",
        "--name",
        "Support",
        "--no-enabled",
        "--status",
        "running",
    ])
    .await;
    assert_eq!(request.url.path(), "/api/public/unstable/topic-maps");
    assert_eq!(
        query_pairs(&request),
        pairs(&[
            ("kind", "snapshot"),
            ("name", "Support"),
            ("enabled", "false"),
            ("status", "running")
        ])
    );

    let request = sent(&["api", "unstable-topic-maps", "get", "live_1"]).await;
    assert_eq!(request.url.path(), "/api/public/unstable/topic-maps/live_1");

    let request = sent(&[
        "api",
        "unstable-topics",
        "get",
        "t-1",
        "--map-kind",
        "live",
        "--map-name",
        "Agents",
    ])
    .await;
    assert_eq!(request.url.path(), "/api/public/unstable/topics/t-1");
    assert_eq!(
        query_pairs(&request),
        pairs(&[("mapName", "Agents"), ("mapKind", "live")])
    );

    let request = sent(&[
        "api",
        "unstable-topics",
        "list",
        "--map-id",
        "live_1",
        "--facet-name",
        "intent",
    ])
    .await;
    assert_eq!(
        query_pairs(&request),
        pairs(&[("mapId", "live_1"), ("facetName", "intent")])
    );

    let request = sent(&[
        "api",
        "unstable-topic-facets",
        "list",
        "--name",
        "intent",
        "--active",
    ])
    .await;
    assert_eq!(
        query_pairs(&request),
        pairs(&[("name", "intent"), ("active", "true")])
    );

    let request = sent(&[
        "api",
        "unstable-topic-summaries",
        "list",
        "--facet-id",
        "f1",
        "--topic-stable-id",
        "t-1",
        "--trace-id",
        "tr1",
        "--state",
        "complete",
        "--assignment-status",
        "outlier",
    ])
    .await;
    assert_eq!(
        query_pairs(&request),
        pairs(&[
            ("facetId", "f1"),
            ("topicStableId", "t-1"),
            ("traceId", "tr1"),
            ("state", "complete"),
            ("assignmentStatus", "outlier")
        ])
    );

    let request = sent(&[
        "api",
        "unstable-topic-assignments",
        "list",
        "--map-kind",
        "snapshot",
        "--topic-name",
        "Refunds",
        "--status",
        "assigned",
    ])
    .await;
    assert_eq!(
        query_pairs(&request),
        pairs(&[
            ("mapKind", "snapshot"),
            ("topicName", "Refunds"),
            ("status", "assigned")
        ])
    );

    let server = MockServer::start().await;
    let output = api(
        &server,
        &["api", "unstable-topic-maps", "list", "--kind", "LIVE"],
    )
    .await;
    assert_eq!(output.exit, Exit::Usage, "{output:?}");
    let output = api(&server, &["api", "unstable-topic-rules", "list"]).await;
    assert_eq!(output.exit, Exit::Usage, "{output:?}");
}

#[cfg(feature = "unstable")]
#[tokio::test]
async fn unstable_billable_units_has_the_official_name() {
    for resource in ["unstable-organizations", "unstable-billable-units"] {
        let request = sent(&[
            "api",
            resource,
            "list-billable-units",
            "--from-timestamp",
            "2026-12-01T00:00:00Z",
            "--to-timestamp",
            "2026-12-08T00:00:00Z",
        ])
        .await;
        assert_eq!(
            request.url.path(),
            "/api/public/unstable/organizations/billable-units",
            "{resource}"
        );
    }
}

/// The organization's audit log export, under `organizations` and its
/// `audit-log-export` alias.
#[tokio::test]
async fn audit_log_export() {
    const PATH: &str = "/api/public/organizations/audit-log-export";
    for resource in ["organizations", "audit-log-export"] {
        let request = sent(&["api", resource, "get-audit-log-export"]).await;
        assert_eq!(request.method.as_str(), "GET", "{resource}");
        assert_eq!(request.url.path(), PATH);

        let request = sent(&[
            "api",
            resource,
            "upsert-audit-log-export",
            "--type",
            "S3",
            "--bucket-name",
            "audit",
            "--region",
            "eu-west-1",
            "--auth-type",
            "ROLE_ARN",
            "--role-arn",
            "arn:aws:iam::123456789012:role/langfuse-audit-export",
            "--export-frequency",
            "daily",
            "--no-enabled",
            "--force-path-style=false",
            "--file-type",
            "JSONL",
            "--export-mode",
            "FULL_HISTORY",
            "--export-field-groups",
            "audit_snapshots",
            "--export-field-groups",
            r#"["audit_query_details"]"#,
        ])
        .await;
        assert_eq!(request.method.as_str(), "PUT");
        assert_eq!(request.url.path(), PATH);
        assert_eq!(
            body_json(&request),
            json!({
                "type": "S3",
                "bucketName": "audit",
                "region": "eu-west-1",
                "authType": "ROLE_ARN",
                "roleArn": "arn:aws:iam::123456789012:role/langfuse-audit-export",
                "exportFrequency": "daily",
                "enabled": false,
                "forcePathStyle": false,
                "fileType": "JSONL",
                "exportMode": "FULL_HISTORY",
                "exportFieldGroups": ["audit_snapshots", "audit_query_details"]
            })
        );

        let request = sent(&["api", resource, "delete-audit-log-export"]).await;
        assert_eq!(request.method.as_str(), "DELETE");
        assert_eq!(request.url.path(), PATH);
    }

    // Without --body-json the required fields are flags: local validation, exit 2.
    let server = MockServer::start().await;
    let output = api(
        &server,
        &[
            "api",
            "organizations",
            "upsert-audit-log-export",
            "--type",
            "S3",
        ],
    )
    .await;
    assert_eq!(output.exit, Exit::Usage, "{output:?}");
}

#[tokio::test]
async fn memberships_email_and_api_key_role() {
    let request = sent(&[
        "api",
        "organizations",
        "list-memberships",
        "--email",
        "Ada@example.com",
    ])
    .await;
    assert_eq!(request.url.path(), "/api/public/organizations/memberships");
    assert_eq!(
        query_pairs(&request),
        pairs(&[("email", "Ada@example.com")])
    );

    let request = sent(&[
        "api",
        "projects",
        "create-api-key",
        "p1",
        "--name",
        "ci",
        "--role",
        "SCORES_INGEST",
    ])
    .await;
    assert_eq!(request.url.path(), "/api/public/projects/p1/apiKeys");
    assert_eq!(
        body_json(&request),
        json!({"name": "ci", "role": "SCORES_INGEST"})
    );

    let server = MockServer::start().await;
    let output = api(
        &server,
        &["api", "projects", "create-api-key", "p1", "--role", "OWNER"],
    )
    .await;
    assert_eq!(output.exit, Exit::Usage, "{output:?}");
}

#[cfg(feature = "unstable")]
#[tokio::test]
async fn unstable_topic_facet_writes() {
    for resource in ["unstable-topic-facets", "unstable-topics"] {
        let request = sent(&[
            "api",
            resource,
            "create",
            "--request-id",
            "req-1",
            "--name",
            "Intent",
            "--prompt",
            "What does the user want?",
            "--output-definition",
            r#"{"labels": {"mode": "fixed", "options": [{"name": "refund"}]}}"#,
        ])
        .await;
        assert_eq!(request.method.as_str(), "POST", "{resource}");
        assert_eq!(request.url.path(), "/api/public/unstable/topic-facets");
        assert_eq!(
            body_json(&request),
            json!({
                "requestId": "req-1",
                "name": "Intent",
                "prompt": "What does the user want?",
                "outputDefinition": {"labels": {"mode": "fixed", "options": [{"name": "refund"}]}}
            })
        );

        let request = sent(&[
            "api",
            resource,
            "update",
            "f1",
            "--if-revision",
            "rev-1",
            "--output-definition",
            r#"{"labels": null}"#,
        ])
        .await;
        assert_eq!(request.method.as_str(), "PATCH");
        assert_eq!(request.url.path(), "/api/public/unstable/topic-facets/f1");
        assert_eq!(
            body_json(&request),
            json!({"ifRevision": "rev-1", "outputDefinition": {"labels": null}})
        );
    }
}

#[cfg(feature = "unstable")]
#[tokio::test]
async fn unstable_topic_map_writes() {
    let request = sent(&[
        "api",
        "unstable-topic-map-previews",
        "create",
        "--window-from",
        "2026-12-01T00:00:00Z",
        "--window-to",
        "2026-12-08T00:00:00Z",
        "--filter",
        "[]",
        "--sample-limit",
        "3",
        "--facets",
        r#"{"facetId": "f1", "version": 2}"#,
    ])
    .await;
    assert_eq!(
        request.url.path(),
        "/api/public/unstable/topic-map-previews"
    );
    assert_eq!(
        body_json(&request),
        json!({
            "window": {"from": "2026-12-01T00:00:00Z", "to": "2026-12-08T00:00:00Z"},
            "filter": [],
            "sampleLimit": 3,
            "facets": [{"facetId": "f1", "version": 2}]
        })
    );

    let request = sent(&[
        "api",
        "unstable-topic-maps",
        "create",
        "--kind",
        "live",
        "--request-id",
        "req-2",
        "--name",
        "Support",
        "--filter",
        r#"{"column": "traceName", "type": "stringOptions", "operator": "any of", "value": ["support"]}"#,
        "--sampling",
        "0.5",
        "--enabled",
        "--facet-ids",
        r#"["f1", "f2"]"#,
    ])
    .await;
    assert_eq!(request.url.path(), "/api/public/unstable/topic-maps");
    assert_eq!(
        body_json(&request),
        json!({
            "kind": "live",
            "requestId": "req-2",
            "name": "Support",
            "filter": [{"column": "traceName", "type": "stringOptions", "operator": "any of", "value": ["support"]}],
            "sampling": 0.5,
            "enabled": true,
            "facetIds": ["f1", "f2"]
        })
    );

    let request = sent(&[
        "api",
        "unstable-topic-maps",
        "create",
        "--kind",
        "snapshot",
        "--request-id",
        "req-3",
        "--name",
        "December",
        "--filter",
        "[]",
        "--window-from",
        "2026-12-01T00:00:00Z",
        "--window-to",
        "2026-12-08T00:00:00Z",
        "--facets",
        r#"[{"facetId": "f1", "version": 2}]"#,
        "--summarize-limit",
        "100",
        "--summarize-selection",
        "random",
    ])
    .await;
    assert_eq!(
        body_json(&request),
        json!({
            "kind": "snapshot",
            "requestId": "req-3",
            "name": "December",
            "filter": [],
            "window": {"from": "2026-12-01T00:00:00Z", "to": "2026-12-08T00:00:00Z"},
            "facets": [{"facetId": "f1", "version": 2}],
            "summarize": {"limit": 100, "selection": "random"}
        })
    );

    let request = sent(&[
        "api",
        "unstable-topic-maps",
        "update",
        "live_1",
        "--if-revision",
        "rev-2",
        "--no-enabled",
    ])
    .await;
    assert_eq!(request.method.as_str(), "PATCH");
    assert_eq!(request.url.path(), "/api/public/unstable/topic-maps/live_1");
    assert_eq!(
        body_json(&request),
        json!({"ifRevision": "rev-2", "enabled": false})
    );

    for resource in ["unstable-topic-maps", "unstable-topics"] {
        let request = sent(&[
            "api",
            resource,
            "delete",
            "snapshot_1",
            "--if-revision",
            "rev-3",
            "--confirm",
        ])
        .await;
        assert_eq!(request.method.as_str(), "DELETE", "{resource}");
        assert_eq!(
            request.url.path(),
            "/api/public/unstable/topic-maps/snapshot_1"
        );
        assert_eq!(
            body_json(&request),
            json!({"ifRevision": "rev-3", "confirm": true})
        );

        let request = sent(&[
            "api",
            resource,
            "create-refresh",
            "live_1",
            "--request-id",
            "req-4",
        ])
        .await;
        assert_eq!(request.method.as_str(), "POST");
        assert_eq!(
            request.url.path(),
            "/api/public/unstable/topic-maps/live_1/refresh"
        );
        assert_eq!(body_json(&request), json!({"requestId": "req-4"}));
    }

    let request = sent(&[
        "api",
        "unstable-topic-maps",
        "get",
        "live_1",
        "--refresh-request-id",
        "req-4",
    ])
    .await;
    assert_eq!(request.url.path(), "/api/public/unstable/topic-maps/live_1");
    assert_eq!(
        query_pairs(&request),
        pairs(&[("refreshRequestId", "req-4")])
    );

    // Local validation (exit 2) before any request: delete needs --confirm, and the
    // variant flags must match --kind.
    let server = MockServer::start().await;
    for args in [
        &[
            "api",
            "unstable-topic-maps",
            "delete",
            "live_1",
            "--if-revision",
            "r",
        ][..],
        &[
            "api",
            "unstable-topic-maps",
            "create",
            "--kind",
            "snapshot",
            "--request-id",
            "r",
            "--name",
            "n",
            "--filter",
            "[]",
            "--window-from",
            "2026-12-01T00:00:00Z",
            "--window-to",
            "2026-12-02T00:00:00Z",
            "--facets",
            "[]",
            "--sampling",
            "0.5",
        ][..],
        &[
            "api",
            "unstable-topic-maps",
            "create",
            "--kind",
            "live",
            "--request-id",
            "r",
            "--name",
            "n",
            "--filter",
            "[]",
            "--sampling",
            "0.5",
            "--facet-ids",
            "f1",
        ][..],
    ] {
        let output = api(&server, args).await;
        assert_eq!(output.exit, Exit::Usage, "{args:?}: {output:?}");
    }
    assert!(server.received_requests().await.unwrap().is_empty());
}
