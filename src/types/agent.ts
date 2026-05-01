export interface AgentConfig {
  id: string;
  name: string;
  description: string;
  model: 'sonnet' | 'opus' | 'haiku';
  systemPrompt: string;
  filePath: string;
  updatedAt: number;
}

export interface AgentUpsertRequest {
  name: string;
  description: string;
  model: 'sonnet' | 'opus' | 'haiku';
  systemPrompt: string;
}
