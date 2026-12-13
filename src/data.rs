//! Shared data store (SWDD-002, SWREQ-009, SYSARCH-008). Contract, implemented.
//!
//! Widgets publish under their own instance ID through `Ctx::publish_dated`, so only the owner
//! can replace its data. Readers get every publisher's items, read-only.

use std::collections::BTreeMap;

use chrono::NaiveDate;

use crate::widget::InstanceId;

/// A dated item: V1's only data kind. Todos publish one per todo with a due date.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DatedItem {
    pub date: NaiveDate,
    pub text: String,
    pub done: bool,
    /// Set by the store to the publishing widget; any value given by the publisher is replaced.
    pub source: InstanceId,
}

#[derive(Debug, Default)]
pub struct SharedData {
    dated: BTreeMap<InstanceId, Vec<DatedItem>>,
}

impl SharedData {
    pub fn new() -> Self {
        Self::default()
    }

    /// Replaces everything `owner` published before. Only reachable through `Ctx`.
    pub(crate) fn publish_dated(&mut self, owner: InstanceId, mut items: Vec<DatedItem>) {
        for item in &mut items {
            item.source = owner;
        }
        self.dated.insert(owner, items);
    }

    /// All dated items from all publishers, ordered by publisher then publish order.
    pub fn dated_items(&self) -> impl Iterator<Item = &DatedItem> {
        self.dated.values().flatten()
    }

    pub fn dated_on(&self, date: NaiveDate) -> impl Iterator<Item = &DatedItem> {
        self.dated_items().filter(move |i| i.date == date)
    }

    /// Called by the core before widgets are rebuilt on reload.
    pub fn clear(&mut self) {
        self.dated.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(d: u32, text: &str) -> DatedItem {
        DatedItem {
            date: NaiveDate::from_ymd_opt(2026, 12, d).unwrap(),
            text: text.into(),
            done: false,
            source: InstanceId(99),
        }
    }

    #[test]
    fn publish_replaces_only_own_items_and_sets_source() {
        let mut s = SharedData::new();
        s.publish_dated(InstanceId(0), vec![item(1, "a"), item(2, "b")]);
        s.publish_dated(InstanceId(1), vec![item(2, "c")]);
        s.publish_dated(InstanceId(0), vec![item(3, "d")]);
        let all: Vec<_> = s.dated_items().map(|i| (i.text.as_str(), i.source)).collect();
        assert_eq!(all, vec![("d", InstanceId(0)), ("c", InstanceId(1))]);
        assert_eq!(s.dated_on(NaiveDate::from_ymd_opt(2026, 12, 2).unwrap()).count(), 1);
        s.clear();
        assert_eq!(s.dated_items().count(), 0);
    }
}
