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
        features: Vec::new(),
    });
    assert_eq!(
        b,
        "{\"type\":\"hello\",\"version\":1,\"pid\":1,\"build\":\"\"}\n"
    );
}

/// C3: what Mail's contact card asks, and the hello that announces it.
#[test]
fn lookups_and_features() {
    let m: ClientMsg = serde_json::from_str(
        r#"{"type":"lookup","req":"7","addresses":["Ana@Work.example","x@y.z"]}"#,
    )
    .unwrap();
    assert!(
        matches!(&m, ClientMsg::Lookup { req, addresses } if req == "7" && addresses.len() == 2)
    );
    let m: ClientMsg =
        serde_json::from_str(r#"{"type":"add_address","id":"c","address":"a@b.c"}"#).unwrap();
    assert!(matches!(m, ClientMsg::AddAddress { .. }));
    let m: ClientMsg =
        serde_json::from_str(r#"{"type":"remove_address","id":"c","address":"a@b.c"}"#).unwrap();
    assert!(matches!(m, ClientMsg::RemoveAddress { .. }));
    let s = line(&ServerMsg::Found {
        req: "7".into(),
        items: vec![Found {
            address: "ana@work.example".into(),
            id: "c".into(),
            name: "Ana".into(),
            ..Default::default()
        }],
    });
    assert!(
        s.starts_with(
            r#"{"type":"found","req":"7","items":[{"address":"ana@work.example","id":"c","name":"Ana""#
        ),
        "{s}"
    );
    let h = line(&ServerMsg::Hello {
        version: VERSION,
        pid: 1,
        build: String::new(),
        exe: String::new(),
        features: FEATURES.iter().map(|f| f.to_string()).collect(),
    });
    assert!(
        h.contains(
            r#""features":["lookup","add_address","remove_address","default_book","duplicates"]"#
        ),
        "{h}"
    );
    // An older Contacts' hello reads as one without features.
    let old: ServerMsg = serde_json::from_str(r#"{"type":"hello","version":1,"pid":2}"#).unwrap();
    assert!(matches!(old, ServerMsg::Hello { features, .. } if features.is_empty()));
}
