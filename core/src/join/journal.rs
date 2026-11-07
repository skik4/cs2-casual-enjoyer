//! The join journal's records: 0.9.7's shapes, with a format version added (03 §13).
//!
//! The journal "only records facts, one JSON object per line, and decides nothing". The
//! core makes the records; the shell writes them (`adapters/src/journal_file.rs`).

use std::fmt::Write as _;

use serde_json::Value;

use crate::time::UnixMs;

/// The format of 1.0's records. 0.9.7's carry none, so a record without `v` is 0.9.7's
/// (03 §16, "Records carry no format version").
pub const FORMAT_VERSION: u64 = 1;

/// One record: `t` and `event`, then its fields in order.
#[derive(Debug, Clone, PartialEq)]
pub struct Record {
    /// When it happened, by the app's clock.
    pub t: UnixMs,
    /// What happened: `attempt-start`, `attempt-end`, `snapshot`, `connect`, `skip`,
    /// `steam-log`, `no-answer`, `gsi`, `seeds`.
    pub event: &'static str,
    /// The fields after `event`, in order.
    pub fields: Vec<(&'static str, Value)>,
}

impl Record {
    /// A record with no fields yet.
    #[must_use]
    pub const fn new(t: UnixMs, event: &'static str) -> Self {
        Self {
            t,
            event,
            fields: Vec::new(),
        }
    }

    /// The record with one more field.
    #[must_use]
    pub fn with(mut self, key: &'static str, value: impl Into<Value>) -> Self {
        self.fields.push((key, value.into()));
        self
    }

    /// A field's value.
    #[must_use]
    pub fn get(&self, key: &str) -> Option<&Value> {
        self.fields
            .iter()
            .find(|(name, _)| *name == key)
            .map(|(_, value)| value)
    }

    /// The record as one line of the journal: `t` and `event` first, as 0.9.7 wrote them,
    /// then the fields in order, then `v`.
    #[must_use]
    pub fn to_line(&self) -> String {
        let mut line = format!("{{\"t\":{},\"event\":{}", self.t.0, Value::from(self.event));
        for (key, value) in &self.fields {
            let _ = write!(line, ",{}:{value}", Value::from(*key));
        }
        let _ = write!(line, ",\"v\":{FORMAT_VERSION}}}");
        line
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    // spec: 03 §13
    #[test]
    fn a_record_is_one_json_object_with_t_and_event_first_and_its_version_last() {
        let record = Record::new(UnixMs(1_762_500_000_123), "connect")
            .with("join", "map-de_dust2")
            .with("why", "start")
            .with("prime", json!({ "only": true, "players": 2 }));
        let line = record.to_line();
        assert_eq!(
            line,
            "{\"t\":1762500000123,\"event\":\"connect\",\"join\":\"map-de_dust2\",\
             \"why\":\"start\",\"prime\":{\"only\":true,\"players\":2},\"v\":1}"
        );
        let parsed: Value = serde_json::from_str(&line).unwrap();
        assert_eq!(parsed["event"], "connect");
        assert_eq!(record.get("why"), Some(&json!("start")));
    }
}
