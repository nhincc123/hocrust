pub mod logic;
pub mod models;

use std::collections::HashMap;
use wasm_bindgen::prelude::*;

use crate::logic::{
    accent_hex, check_short_answer, compute_grade_stats, normalize_short, record_answer,
    search_grade, shuffle_indices,
};
use crate::models::{AppState, GradeData, WrongBankEntry, STORE_KEY};

/// Browser-facing Rust/WASM engine for Sổ Tay Ôn Tập 1–12.
#[wasm_bindgen]
pub struct SotayEngine {
    grades: HashMap<u8, GradeData>,
    state: AppState,
}

#[wasm_bindgen]
impl SotayEngine {
    #[wasm_bindgen(constructor)]
    pub fn new(initial_state_json: Option<String>) -> SotayEngine {
        let state = initial_state_json
            .as_deref()
            .and_then(|s| serde_json::from_str::<AppState>(s).ok())
            .unwrap_or_default();
        SotayEngine {
            grades: HashMap::new(),
            state,
        }
    }

    #[wasm_bindgen(js_name = storeKey)]
    pub fn store_key() -> String {
        STORE_KEY.to_string()
    }

    #[wasm_bindgen(js_name = accentHex)]
    pub fn accent_hex(id: &str) -> String {
        accent_hex(id).to_string()
    }

    /// Load a grade JSON file (e.g. `data/lop11.json`) into the Rust engine.
    #[wasm_bindgen(js_name = loadGradeJson)]
    pub fn load_grade_json(&mut self, json: &str) -> Result<u8, JsValue> {
        let grade: GradeData = serde_json::from_str(json)
            .map_err(|e| JsValue::from_str(&format!("Invalid grade JSON: {e}")))?;
        let id = grade.id;
        self.grades.insert(id, grade);
        Ok(id)
    }

    /// Return aggregated subject stats as JSON for a loaded grade.
    #[wasm_bindgen(js_name = statsJson)]
    pub fn stats_json(&self, grade_id: u8) -> Result<String, JsValue> {
        let grade = self
            .grades
            .get(&grade_id)
            .ok_or_else(|| JsValue::from_str("Grade not loaded"))?;
        let stats = compute_grade_stats(grade);
        serde_json::to_string(&stats)
            .map_err(|e| JsValue::from_str(&format!("Serialize error: {e}")))
    }

    #[wasm_bindgen(js_name = normalizeShort)]
    pub fn normalize_short(input: &str) -> String {
        normalize_short(input)
    }

    #[wasm_bindgen(js_name = checkShortAnswer)]
    pub fn check_short_answer(user_val: &str, expected_val: &str) -> bool {
        check_short_answer(user_val, expected_val)
    }

    #[wasm_bindgen(js_name = searchJson)]
    pub fn search_json(&self, grade_id: u8, query: &str, limit: usize) -> Result<String, JsValue> {
        let grade = self
            .grades
            .get(&grade_id)
            .ok_or_else(|| JsValue::from_str("Grade not loaded"))?;
        let hits = search_grade(grade, query, limit);
        serde_json::to_string(&hits)
            .map_err(|e| JsValue::from_str(&format!("Serialize error: {e}")))
    }

    /// `ts` accepts JS `Date.now()` directly as `number` (`f64`).
    #[wasm_bindgen(js_name = recordAnswerJson)]
    pub fn record_answer_json(
        &mut self,
        entry_json: &str,
        ok: bool,
        today: &str,
        yesterday: &str,
        ts: f64,
    ) -> Result<String, JsValue> {
        let entry: WrongBankEntry = serde_json::from_str(entry_json)
            .map_err(|e| JsValue::from_str(&format!("Invalid entry JSON: {e}")))?;
        let ts_u64 = if ts.is_finite() && ts > 0.0 {
            ts as u64
        } else {
            0
        };
        record_answer(&mut self.state, entry, ok, today, yesterday, ts_u64);
        self.state_json()
    }

    #[wasm_bindgen(js_name = stateJson)]
    pub fn state_json(&self) -> Result<String, JsValue> {
        serde_json::to_string(&self.state)
            .map_err(|e| JsValue::from_str(&format!("Serialize error: {e}")))
    }

    #[wasm_bindgen(js_name = wrongBankCount)]
    pub fn wrong_bank_count(&self) -> usize {
        self.state.wrong_bank.len()
    }

    /// `seed` accepts JS `number` (`f64`) directly.
    #[wasm_bindgen(js_name = shuffleIndices)]
    pub fn shuffle_indices(len: usize, seed: f64) -> Vec<usize> {
        let seed_u64 = if seed.is_finite() && seed >= 0.0 {
            seed as u64
        } else {
            0
        };
        shuffle_indices(len, seed_u64)
    }
}
