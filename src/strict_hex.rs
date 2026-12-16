//! The hex length checks the nostr crate no longer makes.
//!
//! nostr 0.45 decodes hex without checking its length. With faster-hex 2.x a
//! short value is zero-padded (an empty pubkey becomes the all-zero key); with
//! faster-hex 0.10 anything past the expected length is dropped, so an event
//! with extra hex on its id, pubkey or sig still verifies. nostr 0.44 required
//! the exact length, so relay events are checked here before nostr sees them.

use nostr::prelude::Event;
use serde_json::Value;

/// `s` is exactly `len` hex digits, in either case (as nostr 0.44 accepted).
fn is_hex(s: &str, len: usize) -> bool {
    s.len() == len && s.bytes().all(|b| b.is_ascii_hexdigit())
}

/// An event, only if its id, pubkey and sig are hex of exactly the right length.
pub(crate) fn event(v: &Value) -> Option<Event> {
    let exact = |field: &str, len: usize| v.get(field).and_then(Value::as_str).is_some_and(|s| is_hex(s, len));
    if exact("id", 64) && exact("pubkey", 64) && exact("sig", 128) {
        serde_json::from_value(v.clone()).ok()
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use nostr::prelude::{EventBuilder, FinalizeEvent, Keys, Kind};

    #[test]
    fn only_exact_length_hex_reaches_nostr() {
        let ev = EventBuilder::new(Kind::TextNote, "x").finalize(&Keys::generate()).unwrap();
        let v = serde_json::to_value(&ev).unwrap();
        assert_eq!(event(&v).map(|e| e.id), Some(ev.id));
        for (field, len) in [("id", 64), ("pubkey", 64), ("sig", 128)] {
            let good = v[field].as_str().unwrap().to_string();
            let mut upper = v.clone();
            upper[field] = good.to_uppercase().into();
            assert!(event(&upper).is_some(), "uppercase {field}");
            for bad in [
                String::new(),
                good[..len - 2].to_string(),
                format!("{good}ab"),
                format!("{good}{good}"),
                format!("{}zz", &good[..len - 2]),
            ] {
                let mut w = v.clone();
                w[field] = bad.clone().into();
                assert!(event(&w).is_none(), "{field} = {bad:?}");
            }
            let mut missing = v.clone();
            missing.as_object_mut().unwrap().remove(field);
            assert!(event(&missing).is_none(), "{field} missing");
        }
    }
}
