use crate::agent::executor::{AgentExecutor, TaskRequest, TaskResult};
use crate::agent::model::{AgentConfig, AgentUpsertRequest};
use crate::agent::service::AgentService;
use std::path::PathBuf;
use std::sync::OnceLock;
use tauri::command;

static SERVICE: OnceLock<AgentService> = OnceLock::new();

fn get_service() -> &'static AgentService {
    SERVICE.get_or_init(|| {
        let project_dir = std::env::current_dir().unwrap_or_else(|_| {
            dirs::home_dir()
                .unwrap_or_else(|| PathBuf::from("."))
                .join("project")
                .join("ai")
                .join("my-ai-team")
        });
        AgentService::new(project_dir)
    })
}

#[command]
pub fn list_agents() -> Result<Vec<AgentConfig>, String> {
    get_service().list_agents().map_err(|e| e.to_string())
}

#[command]
pub fn get_agent(id: String) -> Result<AgentConfig, String> {
    get_service().get_agent(&id).map_err(|e| e.to_string())
}

#[command]
pub fn create_agent(request: AgentUpsertRequest) -> Result<AgentConfig, String> {
    get_service()
        .create_agent(request)
        .map_err(|e| e.to_string())
}

#[command]
pub fn update_agent(id: String, request: AgentUpsertRequest) -> Result<AgentConfig, String> {
    get_service()
        .update_agent(&id, request)
        .map_err(|e| e.to_string())
}

#[command]
pub fn delete_agent(id: String) -> Result<bool, String> {
    get_service().delete_agent(&id).map_err(|e| e.to_string())
}

#[command]
pub fn validate_agent_name(name: String) -> Result<bool, String> {
    get_service()
        .validate_name(&name)
        .map_err(|e| e.to_string())
}

#[command]
pub fn execute_task(request: TaskRequest) -> Result<TaskResult, String> {
    let service = get_service();
    let agent = service
        .get_agent(&request.agent_id)
        .map_err(|e| e.to_string())?;

    AgentExecutor::execute_with_claude_cli(
        &agent,
        &request.task,
        request.working_dir.as_deref(),
    )
    .map_err(|e| e.to_string())
}

#[command]
pub fn check_claude_cli() -> bool {
    AgentExecutor::check_cli_available()
}
