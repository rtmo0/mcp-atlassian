//! The Jira write calls, registered only with `READ_ONLY_MODE=false`.

use serde_json::{Value, json};

use crate::providers::jira::JiraClient;

impl JiraClient {
    /// Adds a comment written as plain text (blank lines separate paragraphs).
    pub async fn add_comment(&self, issue_key: &str, comment: &str) -> anyhow::Result<Value> {
        self.ensure_issue_allowed(issue_key)?;
        anyhow::ensure!(!comment.trim().is_empty(), "comment is empty");
        let created = self
            .client
            .post_json(
                &format!("rest/api/3/issue/{issue_key}/comment"),
                &json!({ "body": text_to_adf(comment) }),
            )
            .await?;
        Ok(json!({
            "issue_key": issue_key,
            "comment_id": created.get("id").cloned().unwrap_or(Value::Null),
            "created": created.get("created").cloned().unwrap_or(Value::Null),
        }))
    }

    /// Moves the issue along one of its transitions (ids from `jira_get_transitions`), with an optional comment.
    pub async fn transition_issue(
        &self,
        issue_key: &str,
        transition_id: &str,
        comment: Option<&str>,
    ) -> anyhow::Result<Value> {
        self.ensure_issue_allowed(issue_key)?;
        anyhow::ensure!(!transition_id.trim().is_empty(), "transition_id is empty");
        let mut body = json!({ "transition": { "id": transition_id } });
        if let Some(comment) = comment.filter(|text| !text.trim().is_empty()) {
            body["update"] = json!({ "comment": [{ "add": { "body": text_to_adf(comment) } }] });
        }
        self.client
            .post_json(&format!("rest/api/3/issue/{issue_key}/transitions"), &body)
            .await?;
        Ok(json!({
            "issue_key": issue_key,
            "transition_id": transition_id,
            "commented": comment.is_some_and(|text| !text.trim().is_empty()),
        }))
    }
}

/// Plain text as an Atlassian Document: one paragraph per blank-line-separated block, line breaks kept.
pub(crate) fn text_to_adf(text: &str) -> Value {
    let normalized = text.replace("\r\n", "\n");
    let paragraphs: Vec<Value> = normalized
        .split("\n\n")
        .map(|block| block.trim_matches('\n'))
        .filter(|block| !block.trim().is_empty())
        .map(|block| {
            let mut content = Vec::new();
            for (index, line) in block.split('\n').enumerate() {
                if index > 0 {
                    content.push(json!({ "type": "hardBreak" }));
                }
                if !line.is_empty() {
                    content.push(json!({ "type": "text", "text": line }));
                }
            }
            json!({ "type": "paragraph", "content": content })
        })
        .collect();
    json!({ "type": "doc", "version": 1, "content": paragraphs })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plain_text_becomes_paragraphs_with_breaks() {
        let doc = text_to_adf("Done in PR #7.\nTests pass.\n\nSecond paragraph\n");
        assert_eq!(
            doc,
            json!({"type": "doc", "version": 1, "content": [
                {"type": "paragraph", "content": [
                    {"type": "text", "text": "Done in PR #7."},
                    {"type": "hardBreak"},
                    {"type": "text", "text": "Tests pass."}
                ]},
                {"type": "paragraph", "content": [{"type": "text", "text": "Second paragraph"}]}
            ]})
        );
    }
}
