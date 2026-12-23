use serde::{Deserialize, Serialize};
use std::collections::HashMap;

use crate::enums::currency::Currency;
use crate::models::record::Record;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TrackerData {
    pub version: u32,
    pub currency: String,
    pub created_at: String,
    pub last_modified: String,
    pub opening_balance: f64,
    pub categories: HashMap<String, usize>,
    pub subcategories_by_id: HashMap<usize, String>,
    pub subcategories_by_name: HashMap<String, usize>,
    pub next_subcategory_id: usize,
    pub records: Vec<Record>,
    pub next_record_id: usize,
}

impl TrackerData {
    pub fn push_record(&mut self, record: Record) -> &mut Self {
        self.records.push(record);
        self
    }

    pub fn category_id(&self, category: &str) -> Option<usize> {
        self.categories.get(&category.to_lowercase()).copied()
    }

    pub fn miscellaneous_category_id(&self) -> Option<usize> {
        self.category_id("miscellaneous")
    }

    #[deprecated(note = "Use miscellaneous_category_id instead")]
    pub fn miscllaneous_category_id(&self) -> Option<usize> {
        self.miscellaneous_category_id()
    }

    pub fn subcategory_id(&self, name: &str) -> Option<usize> {
        let normalized_name = name.trim().to_lowercase();
        if normalized_name.is_empty() {
            return None;
        }
        self.subcategories_by_name.get(&normalized_name).copied()
    }

    pub fn subcategory_name(&self, id: usize) -> Option<&String> {
        self.subcategories_by_id.get(&id)
    }

    pub fn add_subcategory(&mut self, name: &str) -> usize {
        let normalized_name = name.trim().to_lowercase();
        if normalized_name.is_empty() {
            panic!("subcategory name cannot be empty");
        }

        if let Some(id) = self.subcategories_by_name.get(&normalized_name) {
            return *id;
        }

        let id = self.next_subcategory_id;
        self.next_subcategory_id = self.next_subcategory_id.saturating_add(1);
        self.subcategories_by_id.insert(id, normalized_name.clone());
        self.subcategories_by_name.insert(normalized_name, id);
        id
    }

    pub fn totals(&self) -> (f64, f64) {
        self.records.iter().fold((0.0, 0.0), |mut acc, record| {
            if record.category == 1 {
                acc.0 += record.amount;
            } else if record.category == 2 {
                acc.1 += record.amount;
            }
            acc
        })
    }
}

pub fn default_tracker_json(currency: &Currency, opening_balance: f64) -> serde_json::Value {
    let timestamp = chrono::Utc::now().to_rfc3339();
    let tracker_data = TrackerData {
        version: 1,
        currency: currency.to_string(),
        created_at: timestamp.clone(),
        last_modified: timestamp,
        opening_balance,
        categories: HashMap::from([
            ("income".to_string(), 1),
            ("expense".to_string(), 2),
            ("miscellaneous".to_string(), 3),
        ]),
        subcategories_by_id: HashMap::new(),
        subcategories_by_name: HashMap::new(),
        next_subcategory_id: 1,
        records: Vec::new(),
        next_record_id: 1,
    };
    serde_json::to_value(&tracker_data).unwrap()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::record::Record;

    fn tracker() -> TrackerData {
        serde_json::from_value(default_tracker_json(&Currency::USD, 100.0)).unwrap()
    }

    #[test]
    fn creates_default_tracker() {
        let tracker = tracker();

        assert_eq!(tracker.version, 1);
        assert_eq!(tracker.currency, "USD");
        assert_eq!(tracker.opening_balance, 100.0);
        assert_eq!(tracker.category_id("income"), Some(1));
        assert_eq!(tracker.category_id("unknown"), None);
        assert_eq!(tracker.miscellaneous_category_id(), Some(3));
    }

    #[test]
    fn subcategory_names_are_normalized_and_deduplicated() {
        let mut tracker = tracker();

        let first_id = tracker.add_subcategory("  Salary ");
        let duplicate_id = tracker.add_subcategory("SALARY");

        assert_eq!(first_id, 1);
        assert_eq!(duplicate_id, first_id);
        assert_eq!(tracker.subcategory_id(" salary "), Some(first_id));
        assert_eq!(
            tracker.subcategory_name(first_id).map(String::as_str),
            Some("salary")
        );
    }

    #[test]
    fn totals_only_include_income_and_expense_records() {
        let mut tracker = tracker();
        tracker.push_record(Record {
            id: 1,
            category: 1,
            amount: 50.0,
            subcategory: 0,
            description: "Salary".to_string(),
            date: "2026-12-20".to_string(),
        });
        tracker.push_record(Record {
            id: 2,
            category: 2,
            amount: 20.0,
            subcategory: 0,
            description: "Food".to_string(),
            date: "2026-12-20".to_string(),
        });
        tracker.push_record(Record {
            id: 3,
            category: 3,
            amount: 500.0,
            subcategory: 0,
            description: "Miscellaneous".to_string(),
            date: "2026-12-20".to_string(),
        });

        assert_eq!(tracker.totals(), (50.0, 20.0));
    }
}
