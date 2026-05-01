<script setup lang="ts">
import { ref, onMounted } from 'vue';
import { executorApi } from '@/api/executor';
import type { AgentConfig } from '@/types/agent';
import type { TaskResult } from '@/api/executor';

const props = defineProps<{
  agent: AgentConfig;
}>();

defineEmits<{
  close: [];
}>();

const taskInput = ref('');
const isExecuting = ref(false);
const result = ref<TaskResult | null>(null);
const cliAvailable = ref(false);
const error = ref<string | null>(null);

onMounted(async () => {
  cliAvailable.value = await executorApi.checkClaudeCli();
});

const handleExecute = async () => {
  if (!taskInput.value.trim() || isExecuting.value) return;

  isExecuting.value = true;
  result.value = null;
  error.value = null;

  try {
    result.value = await executorApi.executeTask({
      agentId: props.agent.id,
      task: taskInput.value,
    });
  } catch (e) {
    error.value = String(e);
  } finally {
    isExecuting.value = false;
  }
};

const handleKeydown = (e: KeyboardEvent) => {
  if (e.key === 'Enter' && (e.metaKey || e.ctrlKey)) {
    handleExecute();
  }
};

const formatDuration = (ms: number) => {
  if (ms < 1000) return `${ms}ms`;
  return `${(ms / 1000).toFixed(1)}s`;
};

const clearResult = () => {
  result.value = null;
  error.value = null;
};
</script>

<template>
  <div class="task-panel">
    <div class="panel-header">
      <div class="header-info">
        <span class="agent-icon">🚀</span>
        <div>
          <h3>派发任务</h3>
          <p class="agent-name">给 {{ agent.name }} 发送指令</p>
        </div>
      </div>
      <button class="btn btn-ghost btn-icon" @click="$emit('close')">✕</button>
    </div>

    <div v-if="!cliAvailable" class="cli-warning">
      <span class="warning-icon">⚠️</span>
      <div>
        <p class="warning-title">Claude CLI 未安装</p>
        <p class="warning-desc">请先安装 Claude Code CLI 才能执行任务</p>
        <code class="install-cmd">npm install -g @anthropic-ai/claude-code</code>
      </div>
    </div>

    <div v-else class="panel-body">
      <div class="task-input-area">
        <label class="input-label">
          <span>💬</span>
          <span>任务描述</span>
        </label>
        <textarea
          v-model="taskInput"
          placeholder="描述你希望这个 Agent 完成的任务...&#10;&#10;例如：帮我审查这段代码的质量和安全性"
          class="task-textarea"
          rows="4"
          @keydown="handleKeydown"
        ></textarea>
        <div class="input-footer">
          <span class="hint">Ctrl/Cmd + Enter 执行</span>
          <span class="char-count">{{ taskInput.length }}</span>
        </div>
      </div>

      <button
        class="btn btn-primary btn-execute"
        :disabled="!taskInput.trim() || isExecuting"
        @click="handleExecute"
      >
        <span v-if="isExecuting" class="loading-spinner"></span>
        <span v-else>▶</span>
        <span>{{ isExecuting ? '执行中...' : '执行任务' }}</span>
      </button>

      <!-- 执行结果 -->
      <div v-if="result || error" class="result-area">
        <div class="result-header">
          <h4>
            <span v-if="result?.success" class="status-icon success">✅</span>
            <span v-else class="status-icon error">❌</span>
            <span>执行结果</span>
          </h4>
          <div class="result-meta" v-if="result">
            <span class="duration">{{ formatDuration(result.durationMs) }}</span>
            <button class="btn btn-ghost btn-sm" @click="clearResult">清除</button>
          </div>
        </div>

        <div v-if="error" class="result-error">
          <pre>{{ error }}</pre>
        </div>

        <div v-else-if="result" class="result-content">
          <pre>{{ result.output || '(无输出)' }}</pre>
          <div v-if="result.error" class="result-stderr">
            <p class="stderr-label">错误输出：</p>
            <pre>{{ result.error }}</pre>
          </div>
        </div>
      </div>
    </div>
  </div>
</template>

<style scoped>
.task-panel {
  display: flex;
  flex-direction: column;
  height: 100%;
  background: var(--color-bg);
}

.panel-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: var(--space-xl) var(--space-2xl);
  border-bottom: 1px solid var(--color-border);
  background: var(--color-surface);
}

.header-info {
  display: flex;
  align-items: center;
  gap: var(--space-md);
}

.agent-icon {
  font-size: 24px;
}

.header-info h3 {
  font-size: 16px;
  font-weight: 600;
}

.agent-name {
  font-size: 13px;
  color: var(--color-text-secondary);
}

.cli-warning {
  display: flex;
  gap: var(--space-lg);
  padding: var(--space-xl);
  margin: var(--space-xl);
  background: var(--color-warning)11;
  border: 1px solid var(--color-warning)44;
  border-radius: var(--radius-lg);
}

.warning-icon {
  font-size: 24px;
}

.warning-title {
  font-weight: 600;
  margin-bottom: var(--space-xs);
}

.warning-desc {
  font-size: 13px;
  color: var(--color-text-secondary);
  margin-bottom: var(--space-md);
}

.install-cmd {
  display: inline-block;
  padding: var(--space-sm) var(--space-md);
  background: var(--color-surface);
  border: 1px solid var(--color-border);
  border-radius: var(--radius-sm);
  font-family: monospace;
  font-size: 13px;
}

.panel-body {
  flex: 1;
  padding: var(--space-xl);
  overflow-y: auto;
  display: flex;
  flex-direction: column;
  gap: var(--space-lg);
}

.task-input-area {
  display: flex;
  flex-direction: column;
  gap: var(--space-sm);
}

.input-label {
  display: flex;
  align-items: center;
  gap: var(--space-sm);
  font-size: 14px;
  font-weight: 500;
}

.task-textarea {
  width: 100%;
  min-height: 100px;
  resize: vertical;
}

.input-footer {
  display: flex;
  justify-content: space-between;
  font-size: 12px;
  color: var(--color-text-muted);
}

.btn-execute {
  width: 100%;
  padding: 14px;
  font-size: 15px;
}

.btn-execute:disabled {
  opacity: 0.5;
  cursor: not-allowed;
}

.loading-spinner {
  width: 16px;
  height: 16px;
  border: 2px solid transparent;
  border-top-color: currentColor;
  border-radius: 50%;
  animation: spin 0.6s linear infinite;
}

@keyframes spin {
  to { transform: rotate(360deg); }
}

.result-area {
  flex: 1;
  display: flex;
  flex-direction: column;
  border: 1px solid var(--color-border);
  border-radius: var(--radius-lg);
  overflow: hidden;
  animation: fadeIn var(--transition) ease;
}

.result-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: var(--space-md) var(--space-lg);
  background: var(--color-surface);
  border-bottom: 1px solid var(--color-border);
}

.result-header h4 {
  display: flex;
  align-items: center;
  gap: var(--space-sm);
  font-size: 14px;
  font-weight: 500;
}

.result-meta {
  display: flex;
  align-items: center;
  gap: var(--space-md);
}

.duration {
  font-size: 12px;
  color: var(--color-text-muted);
  font-family: monospace;
}

.result-content {
  flex: 1;
  overflow-y: auto;
  padding: var(--space-lg);
}

.result-content pre {
  font-family: 'SF Mono', 'Fira Code', monospace;
  font-size: 13px;
  line-height: 1.6;
  white-space: pre-wrap;
  word-break: break-word;
  margin: 0;
}

.result-error {
  padding: var(--space-lg);
  background: var(--color-error)11;
}

.result-error pre {
  font-family: monospace;
  font-size: 13px;
  color: var(--color-error);
  white-space: pre-wrap;
  margin: 0;
}

.result-stderr {
  margin-top: var(--space-lg);
  padding-top: var(--space-lg);
  border-top: 1px solid var(--color-border);
}

.stderr-label {
  font-size: 12px;
  color: var(--color-text-muted);
  margin-bottom: var(--space-sm);
}

.status-icon.success {
  color: var(--color-success);
}

.status-icon.error {
  color: var(--color-error);
}
</style>
