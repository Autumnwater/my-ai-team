use super::model::{AgentConfig, AgentUpsertRequest};
use super::parser;
use std::fs;
use std::path::PathBuf;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum ServiceError {
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
    #[error("parse error: {0}")]
    Parse(#[from] parser::ParserError),
    #[error("agent not found: {0}")]
    NotFound(String),
    #[error("invalid name: {0}")]
    InvalidName(String),
    #[error("name already exists: {0}")]
    NameExists(String),
}

pub struct AgentService {
    agents_dir: PathBuf,
}

impl AgentService {
    pub fn new(project_dir: PathBuf) -> Self {
        let agents_dir = project_dir.join(".claude").join("agents");
        fs::create_dir_all(&agents_dir).ok();
        Self { agents_dir }
    }

    pub fn list_agents(&self) -> Result<Vec<AgentConfig>, ServiceError> {
        let mut agents = Vec::new();

        if !self.agents_dir.exists() {
            return Ok(agents);
        }

        for entry in fs::read_dir(&self.agents_dir)? {
            let entry = entry?;
            let path = entry.path();

            if path.extension().and_then(|e| e.to_str()) != Some("md") {
                continue;
            }

            match self.read_agent_file(&path) {
                Ok(agent) => agents.push(agent),
                Err(e) => eprintln!("skip {}: {}", path.display(), e),
            }
        }

        agents.sort_by(|a, b| b.updated_at.cmp(&a.updated_at));
        Ok(agents)
    }

    pub fn get_agent(&self, id: &str) -> Result<AgentConfig, ServiceError> {
        let path = self.agent_path(id);
        if !path.exists() {
            return Err(ServiceError::NotFound(id.to_string()));
        }
        self.read_agent_file(&path)
    }

    pub fn create_agent(&self, request: AgentUpsertRequest) -> Result<AgentConfig, ServiceError> {
        self.validate_name(&request.name)?;

        let path = self.agent_path(&request.name);
        if path.exists() {
            return Err(ServiceError::NameExists(request.name.clone()));
        }

        let content = parser::serialize(&request);
        fs::write(&path, &content)?;

        self.read_agent_file(&path)
    }

    pub fn update_agent(
        &self,
        id: &str,
        request: AgentUpsertRequest,
    ) -> Result<AgentConfig, ServiceError> {
        let old_path = self.agent_path(id);
        if !old_path.exists() {
            return Err(ServiceError::NotFound(id.to_string()));
        }

        // If name changed, rename file
        if id != request.name {
            self.validate_name(&request.name)?;
            let new_path = self.agent_path(&request.name);
            if new_path.exists() {
                return Err(ServiceError::NameExists(request.name.clone()));
            }
            fs::rename(&old_path, &new_path)?;
        }

        let path = self.agent_path(&request.name);
        let content = parser::serialize(&request);
        fs::write(&path, &content)?;

        self.read_agent_file(&path)
    }

    pub fn delete_agent(&self, id: &str) -> Result<bool, ServiceError> {
        let path = self.agent_path(id);
        if !path.exists() {
            return Err(ServiceError::NotFound(id.to_string()));
        }
        fs::remove_file(path)?;
        Ok(true)
    }

    pub fn validate_name(&self, name: &str) -> Result<bool, ServiceError> {
        if name.is_empty() {
            return Err(ServiceError::InvalidName("name cannot be empty".to_string()));
        }
        if !name
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
        {
            return Err(ServiceError::InvalidName(
                "name must contain only lowercase letters, digits, and hyphens".to_string(),
            ));
        }
        if name.starts_with('-') || name.ends_with('-') {
            return Err(ServiceError::InvalidName(
                "name cannot start or end with hyphen".to_string(),
            ));
        }
        Ok(true)
    }

    fn agent_path(&self, id: &str) -> PathBuf {
        self.agents_dir.join(format!("{}.md", id))
    }

    fn read_agent_file(&self, path: &PathBuf) -> Result<AgentConfig, ServiceError> {
        let content = fs::read_to_string(path)?;
        let (fm, body) = parser::parse(&content)?;

        let metadata = fs::metadata(path)?;
        let updated_at = metadata
            .modified()
            .ok()
            .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
            .map(|d| d.as_secs() as i64)
            .unwrap_or(0);

        let id = path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or_default()
            .to_string();

        Ok(AgentConfig {
            id,
            name: fm.name,
            description: fm.description,
            model: fm.model,
            system_prompt: body,
            file_path: path.to_string_lossy().to_string(),
            updated_at,
        })
    }
}
