use super::*;

#[test]
fn requests_read_as_documented() {
    let m: ClientMsg =
        serde_json::from_str(r#"{"type":"complete","req":"1","query":"fam","limit":5}"#).unwrap();
    assert_eq!(
        m,
        ClientMsg::Complete {
            req: "1".into(),
            query: "fam".into(),
            limit: Some(5)
        }
    );
    let m: ClientMsg = serde_json::from_str(r#"{"type":"expand","group":"g"}"#).unwrap();
    assert!(matches!(m, ClientMsg::Expand { group, .. } if group == "g"));
    let m: ClientMsg =
        serde_json::from_str(r#"{"type":"used","addresses":["a@example.org"]}"#).unwrap();
    assert!(matches!(m, ClientMsg::Used { .. }));
    let m: ClientMsg = serde_json::from_str(
        r#"{"type":"save_group","book":"nc/contacts","name":"Family","members":[]}"#,
    )
    .unwrap();
    assert!(matches!(m, ClientMsg::SaveGroup { .. }));
}

#[test]
fn answers_are_tagged() {
    let s = line(&ServerMsg::Completions {
        req: "1".into(),
        items: vec![
            Completion::Group {
                id: "g".into(),
                name: "Family".into(),
                book: "nc/contacts".into(),
                members: 5,
                with_email: 4,
            },
            Completion::Contact {
                id: "c".into(),
                name: "Ana".into(),
                email: "ana@example.org".into(),
                book: "nc/contacts".into(),
                photo: String::new(),
            },
        ],
    });
    assert!(
        s.starts_with(r#"{"type":"completions","req":"1","items":[{"kind":"group","#),
        "{s}"
    );
    assert!(s.contains(r#"{"kind":"contact","id":"c""#));
    assert!(s.ends_with('\n'));
    let b = line(&ServerMsg::Hello {
        version: VERSION,
        pid: 1,
        build: String::new(),
        exe: String::new(),
    });
    assert_eq!(
        b,
        "{\"type\":\"hello\",\"version\":1,\"pid\":1,\"build\":\"\"}\n"
    );
}
