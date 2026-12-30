//! Records and share codes of the bodies there used to be: one on four legs and one
//! with wings, each a set of sliders of its own, which read as animals now.

use serde_json::{Value, json};
use symbios_avatar::AvatarRecord;

const FIXTURE: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/tests/fixtures/older_bodies.jsonl"
);

/// Ninety such records as the last engine that wrote them did, thirty on four legs
/// and sixty with wings, each with its share code and what the two became.
pub fn records() -> Vec<Value> {
    std::fs::read_to_string(FIXTURE)
        .expect("the older bodies")
        .lines()
        .map(|line| serde_json::from_str(line).expect("a line is JSON"))
        .collect()
}

/// The animal a record is, and what it wears.
fn became(record: &AvatarRecord) -> Value {
    let all = serde_json::to_value(record).expect("serialises");
    json!({
        "archetype": all["archetype"],
        "extras": all.get("extras").cloned().unwrap_or(Value::Null),
    })
}

/// What the record of a line and its share code are read as.
fn read(own: &Value) -> [Value; 2] {
    let record: AvatarRecord = serde_json::from_value(own["record"].clone()).expect("reads");
    let code = own["code"].as_str().expect("a code");
    let coded = AvatarRecord::from_share_code("Old", code).expect("decodes");
    [became(&record), became(&coded)]
}

/// **An older body stays the animal it became**: the same species, coat, colours,
/// sliders and pieces from its record as the last engine that knew it gave it, and
/// from its share code. A species or a coat better suited to some of them changes
/// what those become: look at who they are, then write the table anew with
/// `cargo test --test integration older::write -- --ignored`.
#[test]
fn an_older_body_stays_the_animal_it_became() {
    let mut moved = Vec::new();
    for (index, own) in records().iter().enumerate() {
        let [record, code] = read(own);
        for (what, was, now) in [
            ("record", &own["became"], record),
            ("code", &own["from_code"], code),
        ] {
            if *was != now {
                moved.push(format!("{what} {index} was {was}\n   and is {now}"));
            }
        }
    }
    assert!(moved.is_empty(), "{}", moved.join("\n"));
}

#[test]
#[ignore = "writes the table the test above reads"]
fn write() {
    let mut lines = String::new();
    for mut own in records() {
        let [record, code] = read(&own);
        (own["became"], own["from_code"]) = (record, code);
        lines += &format!("{own}\n");
    }
    std::fs::write(FIXTURE, lines).expect("writes");
}
