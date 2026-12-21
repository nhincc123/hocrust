use serde::{Deserialize, Serialize};
use std::collections::HashMap;

pub const STORE_KEY: &str = "sotay_apex_v1";

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GradeData {
    pub id: u8,
    pub name: String,
    pub subjects: Vec<Subject>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Subject {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub has_calculation: bool,
    #[serde(default)]
    pub lessons: Vec<ContentItem>,
    #[serde(default)]
    pub matrices: Vec<ContentItem>,
    #[serde(default)]
    pub formula_notebook_html: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ContentItem {
    pub id: String,
    pub title: String,
    #[serde(default)]
    pub period: Option<String>,
    #[serde(default)]
    pub summary_html: Option<String>,
    #[serde(default)]
    pub levels: HashMap<String, LevelData>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct LevelData {
    #[serde(default)]
    pub mc: Vec<McQuestion>,
    #[serde(default)]
    pub tf: Vec<TfQuestion>,
    #[serde(default)]
    pub short: Vec<ShortQuestion>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct McQuestion {
    pub id: String,
    pub question: String,
    pub options: Vec<String>,
    pub correct: usize,
    pub explanation: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TfQuestion {
    pub id: String,
    pub context: String,
    pub statements: Vec<TfStatement>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TfStatement {
    pub text: String,
    pub answer: bool,
    pub explanation: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ShortQuestion {
    pub id: String,
    pub question: String,
    pub answer: String,
    pub explanation: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AnswerRecord {
    pub ok: bool,
    pub ts: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WrongBankEntry {
    pub uid: String,
    pub g: u8,
    pub sid: String,
    pub s_name: String,
    pub kind: String,
    pub item_id: String,
    pub item_title: String,
    pub lk: String,
    pub q_type: String,
    pub q: serde_json::Value,
    pub ts: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppState {
    #[serde(default = "default_theme")]
    pub theme: String,
    #[serde(default = "default_accent")]
    pub accent: String,
    #[serde(default = "default_grade")]
    pub grade: u8,
    #[serde(default = "default_reader_scale")]
    pub reader_scale: f32,
    #[serde(default = "default_daily_goal")]
    pub daily_goal: u32,
    #[serde(default)]
    pub auto_next: bool,
    #[serde(default)]
    pub streak_days: u32,
    #[serde(default)]
    pub last_study_date: String,
    #[serde(default)]
    pub daily_log: HashMap<String, u32>,
    #[serde(default)]
    pub answered: HashMap<String, AnswerRecord>,
    #[serde(default)]
    pub wrong_bank: HashMap<String, WrongBankEntry>,
}

fn default_theme() -> String {
    "dark".to_string()
}

fn default_accent() -> String {
    "emerald".to_string()
}

fn default_grade() -> u8 {
    11
}

fn default_reader_scale() -> f32 {
    1.0
}

fn default_daily_goal() -> u32 {
    20
}

impl Default for AppState {
    fn default() -> Self {
        Self {
            theme: default_theme(),
            accent: default_accent(),
            grade: default_grade(),
            reader_scale: default_reader_scale(),
            daily_goal: default_daily_goal(),
            auto_next: false,
            streak_days: 0,
            last_study_date: String::new(),
            daily_log: HashMap::new(),
            answered: HashMap::new(),
            wrong_bank: HashMap::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SubjectStats {
    pub id: String,
    pub name: String,
    pub lessons: usize,
    pub matrices: usize,
    pub mc: usize,
    pub tf: usize,
    pub short: usize,
    pub total_questions: usize,
    pub has_calculation: bool,
    pub has_formula: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SearchHit {
    pub subject_id: String,
    pub subject_name: String,
    pub kind: String,
    pub item_id: String,
    pub item_title: String,
    pub level: Option<String>,
    pub q_type: Option<String>,
    pub snippet: String,
}
