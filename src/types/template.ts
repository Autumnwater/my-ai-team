export interface AgentTemplate {
  id: string;
  name: string;
  description: string;
  model: 'sonnet' | 'opus' | 'haiku';
  category: string;
  icon: string;
  tags: string[];
  systemPrompt: string;
}

export interface TemplateCategory {
  id: string;
  name: string;
  icon: string;
}
