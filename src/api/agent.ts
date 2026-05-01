import { invoke } from '@tauri-apps/api/core';
import type { AgentConfig, AgentUpsertRequest } from '@/types/agent';

export const agentApi = {
  listAgents: () => invoke<AgentConfig[]>('list_agents'),

  getAgent: (id: string) => invoke<AgentConfig>('get_agent', { id }),

  createAgent: (request: AgentUpsertRequest) =>
    invoke<AgentConfig>('create_agent', { request }),

  updateAgent: (id: string, request: AgentUpsertRequest) =>
    invoke<AgentConfig>('update_agent', { id, request }),

  deleteAgent: (id: string) => invoke<boolean>('delete_agent', { id }),

  validateAgentName: (name: string) =>
    invoke<boolean>('validate_agent_name', { name }),
};
