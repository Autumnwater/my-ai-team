use super::model::AgentConfig;
use serde::{Deserialize, Serialize};
use std::process::Command;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum ExecutorError {
    #[error("claude CLI not found")]
    CliNotFound,
    #[error("execution failed: {0}")]
    ExecutionFailed(String),
    #[error("timeout")]
    Timeout,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TaskRequest {
    pub agent_id: String,
    pub task: String,
    pub working_dir: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TaskResult {
    pub success: bool,
    pub output: String,
    pub error: Option<String>,
    pub duration_ms: u64,
}

pub struct AgentExecutor;

impl AgentExecutor {
    /// 使用 Claude Code CLI 执行任务
    pub fn execute_with_claude_cli(
        agent: &AgentConfig,
        task: &str,
        working_dir: Option<&str>,
    ) -> Result<TaskResult, ExecutorError> {
        let start = std::time::Instant::now();

        // 构建系统提示词
        let system_prompt = format!(
            "你是一个名为 '{}' 的 AI 助手。\n\n{}",
            agent.name, agent.system_prompt
        );

        // 构建 claude 命令
        let mut cmd = Command::new("claude");

        // 添加系统提示
        cmd.arg("--system-prompt").arg(&system_prompt);

        // 添加任务内容
        cmd.arg("--prompt").arg(task);

        // 设置工作目录
        if let Some(dir) = working_dir {
            cmd.current_dir(dir);
        }

        // 设置模型
        match agent.model.as_str() {
            "opus" => cmd.arg("--model").arg("claude-opus-4-7"),
            "haiku" => cmd.arg("--model").arg("claude-haiku-4-5-20251001"),
            _ => cmd.arg("--model").arg("claude-sonnet-4-6"),
        };

        // 执行命令
        let output = cmd.output().map_err(|e| {
            if e.kind() == std::io::ErrorKind::NotFound {
                ExecutorError::CliNotFound
            } else {
                ExecutorError::ExecutionFailed(e.to_string())
            }
        })?;

        let duration = start.elapsed().as_millis() as u64;

        let stdout = String::from_utf8_lossy(&output.stdout).to_string();
        let stderr = String::from_utf8_lossy(&output.stderr).to_string();

        if output.status.success() {
            Ok(TaskResult {
                success: true,
                output: stdout,
                error: None,
                duration_ms: duration,
            })
        } else {
            Ok(TaskResult {
                success: false,
                output: stdout,
                error: Some(stderr),
                duration_ms: duration,
            })
        }
    }

    /// 检查 Claude CLI 是否可用
    pub fn check_cli_available() -> bool {
        Command::new("claude")
            .arg("--version")
            .output()
            .map(|o| o.status.success())
            .unwrap_or(false)
    }
}
