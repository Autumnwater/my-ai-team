import { invoke } from '@tauri-apps/api/core';

export interface TaskRequest {
  agentId: string;
  task: string;
  workingDir?: string;
}

export interface TaskResult {
  success: boolean;
  output: string;
  error?: string;
  durationMs: number;
}

export const executorApi = {
  executeTask: (request: TaskRequest) =>
    invoke<TaskResult>('execute_task', { request }),

  checkClaudeCli: () => invoke<boolean>('check_claude_cli'),
};
