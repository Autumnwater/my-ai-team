import { defineStore } from 'pinia';
import { ref } from 'vue';
import { agentApi } from '@/api/agent';
import type { AgentConfig, AgentUpsertRequest } from '@/types/agent';

export const useAgentStore = defineStore('agent', () => {
  const agents = ref<AgentConfig[]>([]);
  const loading = ref(false);
  const error = ref<string | null>(null);

  const fetchAgents = async () => {
    loading.value = true;
    error.value = null;
    try {
      agents.value = await agentApi.listAgents();
    } catch (e) {
      error.value = String(e);
    } finally {
      loading.value = false;
    }
  };

  const createAgent = async (request: AgentUpsertRequest) => {
    try {
      const agent = await agentApi.createAgent(request);
      agents.value.push(agent);
      return agent;
    } catch (e) {
      error.value = String(e);
      throw e;
    }
  };

  const updateAgent = async (id: string, request: AgentUpsertRequest) => {
    try {
      const agent = await agentApi.updateAgent(id, request);
      const index = agents.value.findIndex((a) => a.id === id);
      if (index !== -1) {
        agents.value[index] = agent;
      }
      return agent;
    } catch (e) {
      error.value = String(e);
      throw e;
    }
  };

  const deleteAgent = async (id: string) => {
    try {
      await agentApi.deleteAgent(id);
      agents.value = agents.value.filter((a) => a.id !== id);
    } catch (e) {
      error.value = String(e);
      throw e;
    }
  };

  return {
    agents,
    loading,
    error,
    fetchAgents,
    createAgent,
    updateAgent,
    deleteAgent,
  };
});
