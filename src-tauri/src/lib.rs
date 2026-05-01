pub mod agent;
mod commands;

use commands::agent_commands;

pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            agent_commands::list_agents,
            agent_commands::get_agent,
            agent_commands::create_agent,
            agent_commands::update_agent,
            agent_commands::delete_agent,
            agent_commands::validate_agent_name,
            agent_commands::execute_task,
            agent_commands::check_claude_cli,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
