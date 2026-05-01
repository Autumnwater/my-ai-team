use super::model::{AgentUpsertRequest, FrontMatter};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum ParserError {
    #[error("invalid frontmatter: missing opening delimiter")]
    MissingOpeningDelimiter,
    #[error("invalid frontmatter: missing closing delimiter")]
    MissingClosingDelimiter,
    #[error("yaml parse error: {0}")]
    YamlError(#[from] serde_yaml::Error),
}

pub fn parse(content: &str) -> Result<(FrontMatter, String), ParserError> {
    let trimmed = content.trim_start();

    if !trimmed.starts_with("---") {
        return Err(ParserError::MissingOpeningDelimiter);
    }

    let after_first = &trimmed[3..];
    let end = after_first
        .find("---")
        .ok_or(ParserError::MissingClosingDelimiter)?;

    let yaml_str = &after_first[..end];
    let body = after_first[end + 3..].trim();

    let frontmatter: FrontMatter = serde_yaml::from_str(yaml_str)?;
    Ok((frontmatter, body.to_string()))
}

pub fn serialize(request: &AgentUpsertRequest) -> String {
    let frontmatter = FrontMatter {
        name: request.name.clone(),
        description: request.description.clone(),
        model: request.model.clone(),
    };

    let yaml = serde_yaml::to_string(&frontmatter).unwrap_or_default();
    format!("---\n{}---\n\n{}", yaml.trim_end(), request.system_prompt)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_valid() {
        let content = r#"---
name: test-agent
description: A test agent
model: sonnet
---

Hello, I am a test agent."#;

        let (fm, body) = parse(content).unwrap();
        assert_eq!(fm.name, "test-agent");
        assert_eq!(fm.description, "A test agent");
        assert_eq!(fm.model, "sonnet");
        assert_eq!(body, "Hello, I am a test agent.");
    }

    #[test]
    fn test_serialize() {
        let request = AgentUpsertRequest {
            name: "test-agent".to_string(),
            description: "A test agent".to_string(),
            model: "sonnet".to_string(),
            system_prompt: "Hello!".to_string(),
        };

        let result = serialize(&request);
        assert!(result.starts_with("---"));
        assert!(result.contains("name: test-agent"));
        assert!(result.contains("Hello!"));
    }

    #[test]
    fn test_parse_roundtrip() {
        let request = AgentUpsertRequest {
            name: "code-reviewer".to_string(),
            description: "专业代码审查".to_string(),
            model: "opus".to_string(),
            system_prompt: "你是一个代码审查专家。".to_string(),
        };

        let serialized = serialize(&request);
        let (fm, body) = parse(&serialized).unwrap();

        assert_eq!(fm.name, request.name);
        assert_eq!(fm.description, request.description);
        assert_eq!(fm.model, request.model);
        assert_eq!(body, request.system_prompt);
    }
}
