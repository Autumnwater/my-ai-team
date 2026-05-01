<script setup lang="ts">
const model = defineModel<string>({ default: 'sonnet' });

const models = [
  {
    value: 'sonnet',
    label: 'Sonnet',
    desc: '平衡性能与速度',
    icon: '⚡',
    color: '#74b9ff',
    bg: '#3498db11',
  },
  {
    value: 'opus',
    label: 'Opus',
    desc: '最强推理能力',
    icon: '🧠',
    color: '#dda0dd',
    bg: '#9b59b611',
  },
  {
    value: 'haiku',
    label: 'Haiku',
    desc: '极速响应',
    icon: '💨',
    color: '#55efc4',
    bg: '#00b89411',
  },
];
</script>

<template>
  <div class="model-selector">
    <button
      v-for="m in models"
      :key="m.value"
      type="button"
      :class="['model-option', { active: model === m.value }]"
      :style="{
        '--model-color': m.color,
        '--model-bg': m.bg,
      }"
      @click="model = m.value"
    >
      <div class="model-icon">{{ m.icon }}</div>
      <div class="model-info">
        <span class="model-name">{{ m.label }}</span>
        <span class="model-desc">{{ m.desc }}</span>
      </div>
      <div class="model-check" v-if="model === m.value">
        <span>✓</span>
      </div>
    </button>
  </div>
</template>

<style scoped>
.model-selector {
  display: grid;
  grid-template-columns: repeat(3, 1fr);
  gap: var(--space-md);
}

.model-option {
  position: relative;
  display: flex;
  align-items: center;
  gap: var(--space-md);
  padding: var(--space-lg);
  background: var(--model-bg);
  border: 2px solid var(--color-border);
  border-radius: var(--radius-lg);
  cursor: pointer;
  transition: all var(--transition);
  text-align: left;
}

.model-option:hover {
  border-color: var(--model-color);
  background: var(--model-bg);
  transform: translateY(-2px);
  box-shadow: 0 4px 12px rgba(0, 0, 0, 0.2);
}

.model-option.active {
  border-color: var(--model-color);
  background: var(--model-bg);
  box-shadow: 0 0 0 3px color-mix(in srgb, var(--model-color) 20%, transparent);
}

.model-icon {
  font-size: 28px;
  width: 44px;
  height: 44px;
  display: flex;
  align-items: center;
  justify-content: center;
  background: var(--color-surface);
  border-radius: var(--radius-md);
  flex-shrink: 0;
}

.model-option.active .model-icon {
  background: color-mix(in srgb, var(--model-color) 20%, var(--color-surface));
}

.model-info {
  flex: 1;
  display: flex;
  flex-direction: column;
  gap: 2px;
}

.model-name {
  font-weight: 600;
  font-size: 15px;
  color: var(--color-text);
}

.model-desc {
  font-size: 12px;
  color: var(--color-text-secondary);
}

.model-check {
  position: absolute;
  top: 8px;
  right: 8px;
  width: 22px;
  height: 22px;
  display: flex;
  align-items: center;
  justify-content: center;
  background: var(--model-color);
  color: var(--color-bg);
  border-radius: 50%;
  font-size: 12px;
  font-weight: 700;
  animation: checkIn 0.2s ease;
}

@keyframes checkIn {
  from {
    transform: scale(0);
    opacity: 0;
  }
  to {
    transform: scale(1);
    opacity: 1;
  }
}

/* 响应式 */
@media (max-width: 600px) {
  .model-selector {
    grid-template-columns: 1fr;
  }
}
</style>
