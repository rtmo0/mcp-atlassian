//! Jira tools that change things. They are registered only with `READ_ONLY_MODE=false`.

use rmcp::handler::server::wrapper::Parameters;
use rmcp::model::CallToolResult;
use rmcp::{ErrorData as McpError, tool, tool_router};

use crate::server::AtlassianMcpServer;
use crate::server::params::*;

#[tool_router(router = jira_write_tools, vis = "pub(crate)")]
impl AtlassianMcpServer {
    #[tool(
        description = "Add a comment to a Jira issue. Only available when READ_ONLY_MODE=false.",
        annotations(
            title = "Add Comment",
            read_only_hint = false,
            destructive_hint = false
        )
    )]
    async fn jira_add_comment(
        &self,
        Parameters(params): Parameters<JiraAddCommentParams>,
    ) -> Result<CallToolResult, McpError> {
        self.run_jira_json("jira_add_comment", |jira| async move {
            jira.add_comment(&params.issue_key, &params.comment).await
        })
        .await
    }

    #[tool(
        description = "Transition a Jira issue to a new status, optionally with a comment. Get transition ids with jira_get_transitions. Only available when READ_ONLY_MODE=false.",
        annotations(
            title = "Transition Issue",
            read_only_hint = false,
            destructive_hint = false
        )
    )]
    async fn jira_transition_issue(
        &self,
        Parameters(params): Parameters<JiraTransitionIssueParams>,
    ) -> Result<CallToolResult, McpError> {
        self.run_jira_json("jira_transition_issue", |jira| async move {
            jira.transition_issue(
                &params.issue_key,
                &params.transition_id,
                params.comment.as_deref(),
            )
            .await
        })
        .await
    }
}
