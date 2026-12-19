use std::collections::HashMap;
use serde::{Deserialize, Serialize};
use record::Record;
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
    pub fn push_record(&mut self, record: Record) -> &Self {
        self.records.push(record);
        self
    }

    pub fn category_id(&self, category: &str) -> usize {
        self.categories[category]
    }

    pub fn miscllaneous_category_id(&self) -> Option<usize> {
        self.category_by_name.get("miscellaneous").copied();
    }
}