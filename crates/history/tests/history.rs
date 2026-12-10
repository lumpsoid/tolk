use rusqlite::Connection;
use tolk_history::{History, HistoryError, Visit};

fn visit(pack: &str, entry: i64, headword: &str, part_of_speech: Option<&str>) -> Visit {
    Visit {
        pack: pack.to_owned(),
        entry,
        headword: headword.to_owned(),
        part_of_speech: part_of_speech.map(str::to_owned),
        summary: Some(format!("about {headword}")),
        headword_language: "ru".to_owned(),
        gloss_language: "en".to_owned(),
    }
}

fn headwords(history: &History) -> Vec<String> {
    history
        .recent(10)
        .unwrap()
        .into_iter()
        .map(|visited| visited.visit.headword)
        .collect()
}

#[test]
fn visits_are_listed_latest_first() {
    let dir = tempfile::tempdir().unwrap();
    let mut history = History::open(&dir.path().join("history.sqlite")).unwrap();
    history
        .record(&visit("ru-en", 1, "соба́ка", Some("noun")), 100)
        .unwrap();
    history
        .record(&visit("ru-en", 2, "кот", Some("noun")), 200)
        .unwrap();

    let recent = history.recent(10).unwrap();
    assert_eq!(recent.len(), 2);
    assert_eq!(recent[0].visit, visit("ru-en", 2, "кот", Some("noun")));
    assert_eq!(recent[0].at, 200);
    assert_eq!(recent[1].visit.headword, "соба́ка");
    assert_eq!(
        history.visited(recent[1].id).unwrap(),
        Some(recent[1].clone())
    );
}

#[test]
fn a_repeated_visit_moves_to_the_top_once() {
    let dir = tempfile::tempdir().unwrap();
    let mut history = History::open(&dir.path().join("history.sqlite")).unwrap();
    history
        .record(&visit("ru-en", 1, "соба́ка", Some("noun")), 100)
        .unwrap();
    history
        .record(&visit("ru-en", 2, "кот", Some("noun")), 200)
        .unwrap();
    // The pack was rebuilt: the same entry has another id now.
    history
        .record(&visit("ru-en", 9, "соба́ка", Some("noun")), 300)
        .unwrap();

    let recent = history.recent(10).unwrap();
    assert_eq!(headwords(&history), ["соба́ка", "кот"]);
    assert_eq!(recent[0].visit.entry, 9);
    assert_eq!(recent[0].at, 300);
}

#[test]
fn entries_differing_in_pack_or_part_of_speech_are_kept_apart() {
    let dir = tempfile::tempdir().unwrap();
    let mut history = History::open(&dir.path().join("history.sqlite")).unwrap();
    history
        .record(&visit("en-en", 1, "run", Some("verb")), 100)
        .unwrap();
    history
        .record(&visit("en-en", 2, "run", Some("noun")), 200)
        .unwrap();
    history
        .record(&visit("en-ru", 1, "run", Some("verb")), 300)
        .unwrap();
    history
        .record(&visit("en-en", 3, "run", None), 400)
        .unwrap();
    history
        .record(&visit("en-en", 3, "run", None), 500)
        .unwrap();

    assert_eq!(history.recent(10).unwrap().len(), 4);
}

#[test]
fn the_limit_keeps_the_latest() {
    let dir = tempfile::tempdir().unwrap();
    let mut history = History::open(&dir.path().join("history.sqlite")).unwrap();
    for (at, headword) in [(1, "a"), (3, "c"), (2, "b")] {
        history
            .record(&visit("en-en", at, headword, None), at)
            .unwrap();
    }

    let recent = history.recent(2).unwrap();
    let headwords: Vec<_> = recent.iter().map(|v| v.visit.headword.as_str()).collect();
    assert_eq!(headwords, ["c", "b"]);
}

#[test]
fn visits_outlive_a_reopening_and_clear_forgets_them() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("history.sqlite");
    History::open(&path)
        .unwrap()
        .record(&visit("ru-en", 1, "соба́ка", Some("noun")), 100)
        .unwrap();

    let history = History::open(&path).unwrap();
    assert_eq!(headwords(&history), ["соба́ка"]);
    history.clear().unwrap();
    assert!(history.recent(10).unwrap().is_empty());
    assert_eq!(history.visited(1).unwrap(), None);
}

#[test]
fn a_history_from_a_newer_app_is_refused() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("history.sqlite");
    Connection::open(&path)
        .unwrap()
        .pragma_update(None, "user_version", 99)
        .unwrap();

    assert!(matches!(
        History::open(&path),
        Err(HistoryError::Newer { found: 99 })
    ));
}
