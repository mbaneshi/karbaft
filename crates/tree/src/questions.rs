//! A form's own questions, as its block's `props` hold them: what the form
//! asks, and the mark a visitor's send carries back.

use serde_json::Value;

pub struct Question {
    pub label: String,
    /// Empty: the visitor writes; otherwise they post a choice's position.
    pub options: Vec<String>,
    pub required: bool,
}

/// What the block `props` asks of its own, at most four.
pub fn questions_of(props: &Value) -> Vec<Question> {
    let list = props["questions"].as_array().into_iter().flatten();
    list.take(4)
        .filter_map(|q| {
            let options = q["options"].as_str().filter(|_| q["kind"] == "choice");
            let mut question = Question {
                label: q["label"].as_str()?.to_owned(),
                // The same lines the form offers, in the same order; fewer
                // than two is nothing to choose, so the visitor writes.
                options: options
                    .into_iter()
                    .flat_map(str::lines)
                    .filter(|o| !o.trim().is_empty())
                    .take(8)
                    .map(|o| o.trim().to_owned())
                    .collect(),
                required: q["required"] == true,
            };
            if question.options.len() < 2 {
                question.options.clear();
            }
            Some(question)
        })
        .collect()
}

/// A short mark of the question list as a visitor was shown it: the form sends
/// it back, so no answer is filed under a question that moved or changed.
/// Empty when the form asks nothing of its own.
pub fn questions_mark(props: &Value) -> String {
    let asked = questions_of(props);
    if asked.is_empty() {
        return String::new();
    }
    let mut bytes = Vec::new();
    for q in &asked {
        for part in std::iter::once(&q.label).chain(&q.options) {
            bytes.extend_from_slice(part.as_bytes());
            bytes.push(0);
        }
        bytes.push(1);
    }
    karb_base::hash::sha256_hex(&bytes)[..16].to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Recorded from the code that hashed part by part: a form that is open
    /// while the program is upgraded must still be taken.
    #[test]
    fn the_mark_of_a_fixed_form_stays() {
        let props = serde_json::json!({"questions": [
            {"label": "نام محله", "kind": "text", "required": true},
            {"label": "زمان مناسب", "kind": "choice", "options": "صبح\n\n عصر \nشب"},
            {"label": "One choice only", "kind": "choice", "options": "yes"},
        ]});
        assert_eq!(questions_mark(&props), "0798b29119e5446b");
        assert_eq!(questions_mark(&serde_json::json!({})), "");
    }
}
