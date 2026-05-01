<script setup lang="ts">
import type { AgentConfig } from '@/types/agent';

defineProps<{
  agent: AgentConfig;
  selected: boolean;
}>();

defineEmits<{
  select: [agent: AgentConfig];
  delete: [id: string];
}>();

const getModelEmoji = (model: string) => {
  const emojis: Record<string, string> = {
    sonnet: '⚡',
    opus: '🧠',
    haiku: '💨',
  };
  return emojis[model] || '🤖';
};

const truncateText = (text: string, maxLen: number = 50) => {
  if (text.length <= maxLen) return text;
  return text.slice(0, maxLen) + '...';
};
</script>

<template>
  <div
    :class="['agent-card', { selected }]"
    @click="$emit('select', agent)"
  >
    <div class="card-glow" v-if="selected"></div>

    <div class="card-content">
      <div class="card-header">
        <div class="card-icon">
          <span>{{ getModelEmoji(agent.model) }}</span>
        </div>
        <div class="card-info">
          <span class="card-name">{{ agent.name }}</span>
          <span :class="['card-badge', `badge-${agent.model}`]">
            {{ agent.model }}
          </span>
        </div>
        <button
          class="card-delete"
          @click.stop="$emit('delete', agent.id)"
          title="删除"
        >
          <span>×</span>
        </button>
      </div>

      <p class="card-desc">{{ truncateText(agent.description) }}</p>

      <div class="card-footer">
        <span class="card-time">
          <span class="time-icon">🕐</span>
          <span>最近更新</span>
        </span>
      </div>
    </div>
  </div>
</template>

<style scoped>
.agent-card {
  position: relative;
  padding: var(--space-md);
  margin-bottom: var(--space-sm);
  border-radius: var(--radius-lg);
  cursor: pointer;
  transition: all var(--transition);
  border: 1px solid transparent;
  overflow: hidden;
}

.agent-card:hover {
  background: var(--color-surface-hover);
  border-color: var(--color-border);
  transform: translateX(4px);
}

.agent-card.selected {
  background: var(--color-surface-elevated);
  border-color: var(--color-primary);
  box-shadow: var(--shadow-glow), inset 0 0 0 1px var(--color-primary)33;
}

.agent-card.selected .card-content {
  position: relative;
  z-index: 1;
}

.card-glow {
  position: absolute;
  top: 50%;
  left: -20px;
  width: 100px;
  height: 100px;
  background: radial-gradient(circle, var(--color-primary)33 0%, transparent 70%);
  transform: translateY(-50%);
  pointer-events: none;
}

.card-content {
  position: relative;
}

.card-header {
  display: flex;
  align-items: center;
  gap: var(--space-md);
  margin-bottom: var(--space-sm);
}

.card-icon {
  width: 36px;
  height: 36px;
  display: flex;
  align-items: center;
  justify-content: center;
  background: var(--color-surface);
  border-radius: var(--radius-md);
  font-size: 18px;
  flex-shrink: 0;
}

.card-info {
  flex: 1;
  min-width: 0;
  display: flex;
  align-items: center;
  gap: var(--space-sm);
}

.card-name {
  font-weight: 600;
  font-size: 14px;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}

.card-badge {
  padding: 2px 8px;
  border-radius: 10px;
  font-size: 10px;
  font-weight: 600;
  text-transform: uppercase;
  letter-spacing: 0.5px;
  flex-shrink: 0;
}

.badge-sonnet {
  background: #3498db22;
  color: #74b9ff;
}

.badge-opus {
  background: #9b59b622;
  color: #dda0dd;
}

.badge-haiku {
  background: #00b89422;
  color: #55efc4;
}

.card-delete {
  width: 28px;
  height: 28px;
  display: flex;
  align-items: center;
  justify-content: center;
  background: transparent;
  border: none;
  border-radius: var(--radius-sm);
  color: var(--color-text-muted);
  font-size: 18px;
  cursor: pointer;
  opacity: 0;
  transition: all var(--transition);
  flex-shrink: 0;
}

.agent-card:hover .card-delete {
  opacity: 1;
}

.card-delete:hover {
  background: var(--color-error)22;
  color: var(--color-error);
}

.card-desc {
  font-size: 13px;
  color: var(--color-text-secondary);
  line-height: 1.5;
  margin-bottom: var(--space-sm);
  padding-left: 48px;
}

.card-footer {
  padding-left: 48px;
}

.card-time {
  display: flex;
  align-items: center;
  gap: var(--space-xs);
  font-size: 11px;
  color: var(--color-text-muted);
}

.time-icon {
  font-size: 12px;
}

/* 选中状态的动画 */
.agent-card.selected .card-icon {
  background: linear-gradient(135deg, var(--color-primary)33, var(--color-accent)33);
}

.agent-card.selected .card-name {
  color: var(--color-primary-light);
}
</style>
