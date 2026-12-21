use crate::models::{
    AnswerRecord, AppState, ContentItem, GradeData, LevelData, SearchHit, SubjectStats,
    WrongBankEntry,
};

/// Map accent id from index.html to hex color.
pub fn accent_hex(id: &str) -> &'static str {
    match id {
        "emerald" => "#10b981",
        "indigo" => "#6366f1",
        "cyan" => "#06b6d4",
        "amber" => "#f59e0b",
        "rose" => "#f43f5e",
        "violet" => "#8b5cf6",
        _ => "#10b981",
    }
}

/// Port of JS `normalizeShort`:
/// trim -> lowercase -> remove whitespace -> `,` to `.` -> `−` to `-` -> `pi` to `π`
pub fn normalize_short(input: &str) -> String {
    input
        .trim()
        .to_lowercase()
        .chars()
        .filter(|c| !c.is_whitespace())
        .map(|c| match c {
            ',' => '.',
            '−' => '-',
            _ => c,
        })
        .collect::<String>()
        .replace("pi", "π")
}

fn is_plain_decimal(s: &str) -> bool {
    let bytes = s.as_bytes();
    if bytes.is_empty() {
        return false;
    }
    let start = if bytes[0] == b'-' { 1 } else { 0 };
    if start == bytes.len() {
        return false;
    }
    let mut seen_dot = false;
    let mut seen_digit = false;
    for &b in &bytes[start..] {
        if b.is_ascii_digit() {
            seen_digit = true;
        } else if b == b'.' && !seen_dot {
            seen_dot = true;
        } else {
            return false;
        }
    }
    seen_digit
}

/// Port of JS `checkShortAnswer`.
pub fn check_short_answer(user_val: &str, expected_val: &str) -> bool {
    let u = normalize_short(user_val);
    if u.is_empty() {
        return false;
    }

    let parts: Vec<String> = expected_val
        .split(|c| c == ';')
        .flat_map(|seg| seg.split("||"))
        .map(normalize_short)
        .filter(|p| !p.is_empty())
        .collect();

    if parts.iter().any(|p| p == &u) {
        return true;
    }

    if is_plain_decimal(&u) {
        if let Ok(un) = u.parse::<f64>() {
            for p in &parts {
                if is_plain_decimal(p) {
                    if let Ok(pn) = p.parse::<f64>() {
                        if (un - pn).abs() < 1e-4 {
                            return true;
                        }
                    }
                }
            }
        }
    }

    false
}

pub fn count_level(level: &LevelData) -> (usize, usize, usize) {
    (level.mc.len(), level.tf.len(), level.short.len())
}

pub fn count_item(item: &ContentItem) -> (usize, usize, usize) {
    item.levels.values().fold((0, 0, 0), |acc, lvl| {
        let (mc, tf, sh) = count_level(lvl);
        (acc.0 + mc, acc.1 + tf, acc.2 + sh)
    })
}

pub fn compute_grade_stats(grade: &GradeData) -> Vec<SubjectStats> {
    grade
        .subjects
        .iter()
        .map(|s| {
            let mut mc = 0;
            let mut tf = 0;
            let mut short = 0;
            for item in s.lessons.iter().chain(s.matrices.iter()) {
                let (a, b, c) = count_item(item);
                mc += a;
                tf += b;
                short += c;
            }
            SubjectStats {
                id: s.id.clone(),
                name: s.name.clone(),
                lessons: s.lessons.len(),
                matrices: s.matrices.len(),
                mc,
                tf,
                short,
                total_questions: mc + tf + short,
                has_calculation: s.has_calculation,
                has_formula: s
                    .formula_notebook_html
                    .as_deref()
                    .map(|h| !h.is_empty())
                    .unwrap_or(false),
            }
        })
        .collect()
}

/// Port of JS `recordAnswer` with explicit `today` and `yesterday` (`YYYY-MM-DD`) and `ts` (ms)
/// so the function stays pure and testable without OS/browser clock dependencies.
pub fn record_answer(
    state: &mut AppState,
    entry: WrongBankEntry,
    ok: bool,
    today: &str,
    yesterday: &str,
    ts: u64,
) {
    *state.daily_log.entry(today.to_string()).or_insert(0) += 1;

    if state.last_study_date != today {
        state.streak_days = if state.last_study_date == yesterday {
            state.streak_days.saturating_add(1)
        } else {
            1
        };
        state.last_study_date = today.to_string();
    }

    let uid = entry.uid.clone();
    state.answered.insert(uid.clone(), AnswerRecord { ok, ts });

    if ok {
        state.wrong_bank.remove(&uid);
    } else {
        let mut stored = entry;
        stored.ts = ts;
        state.wrong_bank.insert(uid, stored);
    }
}

/// Case-insensitive search across lessons, matrices, and question text in a grade.
pub fn search_grade(grade: &GradeData, query: &str, limit: usize) -> Vec<SearchHit> {
    let q = query.trim().to_lowercase();
    if q.is_empty() || limit == 0 {
        return Vec::new();
    }

    let mut hits = Vec::new();
    'outer: for subject in &grade.subjects {
        let groups = [("lesson", &subject.lessons), ("matrix", &subject.matrices)];
        for (kind, items) in groups {
            for item in items {
                if item.title.to_lowercase().contains(&q) {
                    hits.push(SearchHit {
                        subject_id: subject.id.clone(),
                        subject_name: subject.name.clone(),
                        kind: kind.to_string(),
                        item_id: item.id.clone(),
                        item_title: item.title.clone(),
                        level: None,
                        q_type: None,
                        snippet: item.title.clone(),
                    });
                    if hits.len() >= limit {
                        break 'outer;
                    }
                }

                for (lk, lvl) in &item.levels {
                    for mc in &lvl.mc {
                        if mc.question.to_lowercase().contains(&q) {
                            hits.push(SearchHit {
                                subject_id: subject.id.clone(),
                                subject_name: subject.name.clone(),
                                kind: kind.to_string(),
                                item_id: item.id.clone(),
                                item_title: item.title.clone(),
                                level: Some(lk.clone()),
                                q_type: Some("mc".to_string()),
                                snippet: mc.question.clone(),
                            });
                            if hits.len() >= limit {
                                break 'outer;
                            }
                        }
                    }
                    for tf in &lvl.tf {
                        if tf.context.to_lowercase().contains(&q) {
                            hits.push(SearchHit {
                                subject_id: subject.id.clone(),
                                subject_name: subject.name.clone(),
                                kind: kind.to_string(),
                                item_id: item.id.clone(),
                                item_title: item.title.clone(),
                                level: Some(lk.clone()),
                                q_type: Some("tf".to_string()),
                                snippet: tf.context.clone(),
                            });
                            if hits.len() >= limit {
                                break 'outer;
                            }
                        }
                    }
                    for sh in &lvl.short {
                        if sh.question.to_lowercase().contains(&q) {
                            hits.push(SearchHit {
                                subject_id: subject.id.clone(),
                                subject_name: subject.name.clone(),
                                kind: kind.to_string(),
                                item_id: item.id.clone(),
                                item_title: item.title.clone(),
                                level: Some(lk.clone()),
                                q_type: Some("short".to_string()),
                                snippet: sh.question.clone(),
                            });
                            if hits.len() >= limit {
                                break 'outer;
                            }
                        }
                    }
                }
            }
        }
    }

    hits
}

/// Deterministic Fisher-Yates shuffle (no extra crates needed).
pub fn shuffle_indices(len: usize, seed: u64) -> Vec<usize> {
    let mut out: Vec<usize> = (0..len).collect();
    let mut state = seed;
    for i in (1..len).rev() {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let j = (state as usize) % (i + 1);
        out.swap(i, j);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_short_answer_grading() {
        assert_eq!(normalize_short("  2,5 π  "), "2.5π");
        assert_eq!(normalize_short("−3,14"), "-3.14");
        assert!(check_short_answer("2,5", "2.5"));
        assert!(check_short_answer("3.1416", "3.14162; 22/7"));
        assert!(check_short_answer("2 pi", "2π||6.28"));
        assert!(!check_short_answer("", "2.5"));
        assert!(!check_short_answer("99", "2.5"));
    }

    #[test]
    fn test_record_answer_streak_and_wrong_bank() {
        let mut st = AppState::default();
        let entry = WrongBankEntry {
            uid: "11:toan:b1:mc:q1".to_string(),
            g: 11,
            sid: "toan".to_string(),
            s_name: "Toán".to_string(),
            kind: "lesson".to_string(),
            item_id: "b1".to_string(),
            item_title: "Bài 1".to_string(),
            lk: "nho".to_string(),
            q_type: "mc".to_string(),
            q: serde_json::json!({"id": "q1"}),
            ts: 0,
        };

        record_answer(&mut st, entry.clone(), false, "2026-12-20", "2026-12-19", 1000);
        assert_eq!(st.streak_days, 1);
        assert_eq!(st.wrong_bank.len(), 1);
        assert_eq!(st.daily_log.get("2026-12-20"), Some(&1));

        record_answer(&mut st, entry, true, "2026-12-21", "2026-12-20", 2000);
        assert_eq!(st.streak_days, 2);
        assert_eq!(st.wrong_bank.len(), 0);
    }

    #[test]
    fn test_parse_real_lop11_json() {
        let raw = include_str!("../data/lop11.json");
        let grade: GradeData = serde_json::from_str(raw).expect("valid lop11.json");
        assert_eq!(grade.id, 11);
        assert_eq!(grade.subjects.len(), 8);

        let stats = compute_grade_stats(&grade);
        let total_mc: usize = stats.iter().map(|s| s.mc).sum();
        let total_tf: usize = stats.iter().map(|s| s.tf).sum();
        let total_short: usize = stats.iter().map(|s| s.short).sum();
        let total_lessons: usize = stats.iter().map(|s| s.lessons).sum();
        let total_matrices: usize = stats.iter().map(|s| s.matrices).sum();

        assert_eq!(total_lessons, 62);
        assert_eq!(total_matrices, 12);
        assert_eq!(total_mc, 2519);
        assert_eq!(total_tf, 832);
        assert_eq!(total_short, 314);
        assert_eq!(total_mc + total_tf + total_short, 3665);
    }
}
