use ostrakon_domain::{ChangeOp, EntryKind};
use ostrakon_store::{Entry, Pending};
use serde_json::{Map, Value, json};
use time::macros::format_description;

/// An entry as consumers see it, in snapshots and in upsert lines. `dhash` is hex text, because
/// JSON numbers lose 64 bit precision.
#[must_use]
pub fn entry_object(entry: &Entry) -> Map<String, Value> {
    let date = format_description!("[year]-[month]-[day]");
    let day = |t: time::OffsetDateTime| t.format(&date).unwrap_or_default();
    let mut object = Map::new();
    object.insert("id".into(), json!(entry.id.to_string()));
    object.insert("type".into(), json!(entry.kind));
    match entry.kind {
        EntryKind::Image => {
            object.insert("sha256".into(), json!(entry.sha256.map(|s| s.to_string())));
            object.insert("dhash".into(), json!(entry.dhash.map(|d| d.to_string())));
        }
        EntryKind::Domain | EntryKind::Url => {
            object.insert("value".into(), json!(entry.value));
        }
    }
    object.insert("category".into(), json!(entry.category));
    object.insert("tier".into(), json!(entry.status));
    object.insert("first_seen".into(), json!(day(entry.first_seen)));
    object.insert("expires_at".into(), json!(day(entry.last_seen + entry.kind.lifetime())));
    object
}

/// The line for a numbered change. An upsert whose entry is no longer published by the time it is
/// numbered goes out as a removal, so the feed never carries an unpublished entry.
#[must_use]
pub fn render(seq: i64, pending: &Pending) -> Value {
    if pending.op == ChangeOp::Upsert && pending.entry.status.is_published() {
        let mut line = entry_object(&pending.entry);
        line.insert("seq".into(), json!(seq));
        line.insert("op".into(), json!(ChangeOp::Upsert));
        Value::Object(line)
    } else {
        json!({ "seq": seq, "op": ChangeOp::Remove, "id": pending.entry.id.to_string() })
    }
}

#[cfg(test)]
mod tests {
    use ostrakon_domain::{Category, DHash, Sha256, Status};
    use time::macros::datetime;
    use uuid::Uuid;

    use super::*;

    fn pending(op: ChangeOp, status: Status) -> Pending {
        Pending {
            id: 1,
            op,
            entry: Entry {
                id: Uuid::nil(),
                kind: EntryKind::Image,
                value: None,
                sha256: Some(Sha256::of(b"x")),
                dhash: Some(DHash(0xc3a1_f0e4_b2d0_9817)),
                category: Category::Casino,
                status,
                first_seen: datetime!(2026-12-19 10:00 UTC),
                last_seen: datetime!(2026-12-19 10:00 UTC),
            },
        }
    }

    #[test]
    fn upserts_carry_the_entry_and_removals_only_the_id() {
        let line = render(1042, &pending(ChangeOp::Upsert, Status::Confirmed));
        assert_eq!(line["dhash"], "c3a1f0e4b2d09817");
        assert_eq!(line["tier"], "confirmed");
        assert_eq!(line["expires_at"], "2027-12-19");
        assert_eq!(line["op"], "upsert");
        assert_eq!(line["seq"], 1042);
        let gone = render(1043, &pending(ChangeOp::Upsert, Status::Rejected));
        assert_eq!(gone, json!({ "seq": 1043, "op": "remove", "id": Uuid::nil().to_string() }));
    }
}
