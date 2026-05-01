use agent_teams_lib::agent::model::{AgentConfig, AgentUpsertRequest};
use agent_teams_lib::agent::parser;
use agent_teams_lib::agent::service::AgentService;
use std::path::PathBuf;

#[test]
fn test_create_and_read_agent() {
    // 使用临时目录
    let temp_dir = std::env::temp_dir().join("agent-teams-test");
    let _ = std::fs::remove_dir_all(&temp_dir);
    std::fs::create_dir_all(&temp_dir).unwrap();

    let service = AgentService::new(temp_dir.clone());

    // 创建 Agent
    let request = AgentUpsertRequest {
        name: "test-agent".to_string(),
        description: "测试 Agent".to_string(),
        model: "sonnet".to_string(),
        system_prompt: "你是一个测试助手。".to_string(),
    };

    let result = service.create_agent(request);
    assert!(result.is_ok(), "创建 Agent 失败: {:?}", result.err());

    let agent = result.unwrap();
    assert_eq!(agent.name, "test-agent");
    assert_eq!(agent.description, "测试 Agent");
    assert_eq!(agent.model, "sonnet");
    assert_eq!(agent.system_prompt, "你是一个测试助手。");

    // 读取 Agent
    let read_result = service.get_agent("test-agent");
    assert!(read_result.is_ok(), "读取 Agent 失败: {:?}", read_result.err());

    let read_agent = read_result.unwrap();
    assert_eq!(read_agent.name, "test-agent");
    assert_eq!(read_agent.system_prompt, "你是一个测试助手。");

    // 列出 Agents
    let list_result = service.list_agents();
    assert!(list_result.is_ok(), "列出 Agents 失败: {:?}", list_result.err());

    let agents = list_result.unwrap();
    assert_eq!(agents.len(), 1);
    assert_eq!(agents[0].name, "test-agent");

    // 清理
    let _ = std::fs::remove_dir_all(&temp_dir);
}

#[test]
fn test_serialize_deserialize_roundtrip() {
    let request = AgentUpsertRequest {
        name: "code-reviewer".to_string(),
        description: "代码审查专家".to_string(),
        model: "opus".to_string(),
        system_prompt: "你是代码审查专家。".to_string(),
    };

    // 序列化为 JSON
    let json = serde_json::to_string(&request).unwrap();

    // 验证 JSON 使用 camelCase
    assert!(json.contains("systemPrompt"), "JSON 应该包含 systemPrompt 字段");
    assert!(json.contains("system_prompt") == false, "JSON 不应该包含 system_prompt 字段");

    // 反序列化
    let deserialized: AgentUpsertRequest = serde_json::from_str(&json).unwrap();
    assert_eq!(deserialized.name, request.name);
    assert_eq!(deserialized.system_prompt, request.system_prompt);
}

#[test]
fn test_agent_config_camelcase() {
    let config = AgentConfig {
        id: "test".to_string(),
        name: "test-agent".to_string(),
        description: "测试".to_string(),
        model: "sonnet".to_string(),
        system_prompt: "提示词".to_string(),
        file_path: "/path/to/file".to_string(),
        updated_at: 1234567890,
    };

    // 序列化为 JSON
    let json = serde_json::to_string(&config).unwrap();

    // 验证 JSON 使用 camelCase
    assert!(json.contains("systemPrompt"), "JSON 应该包含 systemPrompt");
    assert!(json.contains("filePath"), "JSON 应该包含 filePath");
    assert!(json.contains("updatedAt"), "JSON 应该包含 updatedAt");

    // 反序列化
    let deserialized: AgentConfig = serde_json::from_str(&json).unwrap();
    assert_eq!(deserialized.system_prompt, config.system_prompt);
    assert_eq!(deserialized.file_path, config.file_path);
    assert_eq!(deserialized.updated_at, config.updated_at);
}
