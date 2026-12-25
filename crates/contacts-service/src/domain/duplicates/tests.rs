use super::*;
use crate::domain::index::tests::entry;

fn card(book: &str, file: &str, fn_: &str, rest: &str) -> Entry {
    let body = format!("VERSION:3.0\r\nUID:{file}\r\nFN:{fn_}\r\n{rest}");
    entry(book, file, &body)
}

fn found(entries: Vec<Entry>) -> Vec<(Vec<String>, Vec<Reason>)> {
    find(&Index::new(entries), &Default::default())
        .into_iter()
        .map(|s| {
            let mut ids: Vec<String> = s
                .ids
                .iter()
                .map(|i| i.rsplit('/').next().unwrap().to_string())
                .collect();
            ids.sort();
            (ids, s.reasons)
        })
        .collect()
}

#[test]
fn the_same_email_in_any_case_even_across_books() {
    let got = found(vec![
        card("a/one", "1", "Bob Stone", "EMAIL:Bob@Example.org\r\n"),
        card("b/two", "2", "R. Stone", "EMAIL:bob@example.org\r\n"),
        card("a/one", "3", "Cy Young", "EMAIL:cy@example.org\r\n"),
    ]);
    assert_eq!(got, [(vec!["1".into(), "2".into()], vec![Reason::Email])]);
}

#[test]
fn a_number_written_nationally_and_internationally() {
    let got = found(vec![
        card("a/one", "1", "Ana Weiss", "TEL:+43 (0) 660 123 45 67\r\n"),
        card("a/one", "2", "Ana", "TEL:0660/1234567\r\n"),
    ]);
    assert_eq!(got, [(vec!["1".into(), "2".into()], vec![Reason::Phone])]);
}

#[test]
fn a_family_landline_is_not_a_duplicate() {
    let home = "TEL:+46 8 555 014 22\r\n";
    assert!(
        found(vec![
            card("a/one", "1", "Oma Lindqvist", home),
            card("a/one", "2", "Maya Lindqvist", home),
        ])
        .is_empty()
    );
}

#[test]
fn the_same_name_in_any_order_accents_folded() {
    let got = found(vec![
        card("a/one", "1", "Tomás Rivera", ""),
        card("a/one", "2", "rivera tomas", ""),
    ]);
    assert_eq!(got, [(vec!["1".into(), "2".into()], vec![Reason::Name])]);
}

#[test]
fn one_word_names_match_only_when_one_card_is_bare() {
    let two = |a: &str, b: &str| {
        found(vec![
            card("a/one", "1", "Mum", a),
            card("a/one", "2", "Mum", b),
        ])
        .len()
    };
    assert_eq!(two("EMAIL:a@x.example\r\n", "EMAIL:b@x.example\r\n"), 0);
    assert_eq!(two("EMAIL:a@x.example\r\n", ""), 1);
}

#[test]
fn chains_become_one_suggestion_with_every_reason() {
    let got = found(vec![
        card("a/one", "1", "Jo Berg", "EMAIL:jo@x.example\r\n"),
        card("a/one", "2", "J Berg", "EMAIL:jo@x.example\r\n"),
        card("a/one", "3", "Jo Berg", ""),
    ]);
    assert_eq!(
        got,
        [(
            vec!["1".into(), "2".into(), "3".into()],
            vec![Reason::Email, Reason::Name]
        )]
    );
}

#[test]
fn groups_and_read_only_cards_are_left_out() {
    let mut ro = card("a/one", "1", "Ana Weiss", "");
    ro.writable = false;
    let group = |f: &str| card("a/one", f, "Ana Weiss", "KIND:group\r\n");
    assert!(found(vec![ro, card("a/one", "2", "Ana Weiss", ""), group("3")]).is_empty());
}

#[test]
fn two_country_codes_are_two_numbers() {
    assert!(
        found(vec![
            card("a/one", "1", "Ana Weiss", "TEL:+43 660 1234567\r\n"),
            card("a/one", "2", "Ana", "TEL:+44 660 1234567\r\n"),
        ])
        .is_empty()
    );
}

#[test]
fn not_the_same_stays_answered() {
    let ix = Index::new(vec![
        card("a/one", "1", "Ana Weiss", ""),
        card("b/two", "2", "Ana Weiss", ""),
    ]);
    let no = [pair(&ix.entries[0], &ix.entries[1])].into_iter().collect();
    assert!(find(&ix, &no).is_empty());
}
