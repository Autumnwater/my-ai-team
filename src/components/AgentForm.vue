<script setup lang="ts">
import { ref, onMounted } from 'vue';
import { useAgentStore } from '@/stores/agent';
import ModelSelector from './ModelSelector.vue';
import type { AgentConfig, AgentUpsertRequest } from '@/types/agent';

const props = defineProps<{
  agent?: AgentConfig;
  initialData?: Partial<AgentConfig>;
}>();

const emit = defineEmits<{
  saved: [];
  cancel: [];
}>();

const store = useAgentStore();

const form = ref<AgentUpsertRequest>({
  name: '',
  description: '',
  model: 'sonnet',
  systemPrompt: '',
});

const errors = ref<Partial<Record<keyof AgentUpsertRequest, string>>>({});
const submitting = ref(false);
const activeTab = ref<'edit' | 'preview'>('edit');

onMounted(() => {
  if (props.agent) {
    form.value = {
      name: props.agent.name,
      description: props.agent.description,
      model: props.agent.model,
      systemPrompt: props.agent.systemPrompt,
    };
  } else if (props.initialData) {
    form.value = {
      name: props.initialData.name || '',
      description: props.initialData.description || '',
      model: props.initialData.model || 'sonnet',
      systemPrompt: props.initialData.systemPrompt || '',
    };
  }
});

const validate = (): boolean => {
  errors.value = {};

  if (!form.value.name.trim()) {
    errors.value.name = '名称不能为空';
  } else if (!/^[a-z0-9-]+$/.test(form.value.name)) {
    errors.value.name = '名称只能包含小写字母、数字和连字符';
  } else if (form.value.name.length < 2) {
    errors.value.name = '名称至少需要 2 个字符';
  }

  if (!form.value.description.trim()) {
    errors.value.description = '描述不能为空';
  } else if (form.value.description.length > 100) {
    errors.value.description = '描述不能超过 100 个字符';
  }

  if (!form.value.systemPrompt.trim()) {
    errors.value.systemPrompt = '系统提示词不能为空';
  }

  return Object.keys(errors.value).length === 0;
};

const handleSubmit = async () => {
  if (!validate()) return;

  submitting.value = true;
  try {
    if (props.agent) {
      await store.updateAgent(props.agent.id, form.value);
    } else {
      await store.createAgent(form.value);
    }
    emit('saved');
  } catch (e) {
    errors.value.name = String(e);
  } finally {
    submitting.value = false;
  }
};

const previewContent = () => {
  return form.value.systemPrompt || '（暂无内容）';
};
</script>

<template>
  <form class="agent-form" @submit.prevent="handleSubmit">
    <!-- 名称 -->
    <div class="form-group">
      <label class="form-label">
        <span class="label-icon">📝</span>
        <span>名称</span>
        <span class="required">*</span>
      </label>
      <input
        v-model="form.name"
        type="text"
        placeholder="code-reviewer"
        :class="['form-input', { error: errors.name }]"
        :disabled="!!agent"
      />
      <div class="form-footer">
        <span v-if="errors.name" class="error-text">{{ errors.name }}</span>
        <span v-else class="help-text">小写字母、数字和连字符，创建后不可修改</span>
      </div>
    </div>

    <!-- 描述 -->
    <div class="form-group">
      <label class="form-label">
        <span class="label-icon">💬</span>
        <span>描述</span>
        <span class="required">*</span>
      </label>
      <input
        v-model="form.description"
        type="text"
        placeholder="专业代码审查 agent"
        :class="['form-input', { error: errors.description }]"
      />
      <div class="form-footer">
        <span v-if="errors.description" class="error-text">{{ errors.description }}</span>
        <span v-else class="char-count">{{ form.description.length }}/100</span>
      </div>
    </div>

    <!-- 模型选择 -->
    <div class="form-group">
      <label class="form-label">
        <span class="label-icon">🤖</span>
        <span>模型</span>
      </label>
      <ModelSelector v-model="form.model" />
    </div>

    <!-- 系统提示词 -->
    <div class="form-group">
      <label class="form-label">
        <span class="label-icon">💡</span>
        <span>系统提示词</span>
        <span class="required">*</span>
      </label>

      <div class="editor-tabs">
        <button
          type="button"
          :class="['tab', { active: activeTab === 'edit' }]"
          @click="activeTab = 'edit'"
        >
          <span>✏️</span>
          <span>编辑</span>
        </button>
        <button
          type="button"
          :class="['tab', { active: activeTab === 'preview' }]"
          @click="activeTab = 'preview'"
        >
          <span>👁️</span>
          <span>预览</span>
        </button>
      </div>

      <div class="editor-container">
        <textarea
          v-if="activeTab === 'edit'"
          v-model="form.systemPrompt"
          placeholder="你是一个专业的代码审查专家...&#10;&#10;## 职责&#10;- 审查代码质量&#10;- 发现潜在问题"
          :class="['form-textarea', { error: errors.systemPrompt }]"
          rows="8"
        ></textarea>
        <div v-else class="preview-area">
          <pre>{{ previewContent() }}</pre>
        </div>
      </div>

      <div class="form-footer">
        <span v-if="errors.systemPrompt" class="error-text">{{ errors.systemPrompt }}</span>
        <span v-else class="help-text">支持 Markdown 格式</span>
      </div>
    </div>

    <!-- 操作按钮 -->
    <div class="form-actions">
      <button type="button" class="btn btn-ghost" @click="$emit('cancel')">
        取消
      </button>
      <button type="submit" class="btn btn-primary" :disabled="submitting">
        <span v-if="submitting" class="loading-spinner"></span>
        <span v-else>💾</span>
        <span>{{ submitting ? '保存中...' : (agent ? '更新' : '创建') }}</span>
      </button>
    </div>
  </form>
</template>

<style scoped>
.agent-form {
  display: flex;
  flex-direction: column;
  gap: var(--space-xl);
  animation: fadeIn var(--transition) ease;
}

.form-group {
  display: flex;
  flex-direction: column;
  gap: var(--space-sm);
}

.form-label {
  display: flex;
  align-items: center;
  gap: var(--space-sm);
  font-size: 14px;
  font-weight: 500;
  color: var(--color-text);
}

.label-icon {
  font-size: 16px;
}

.required {
  color: var(--color-error);
  font-weight: 600;
}

.form-input {
  width: 100%;
}

.form-input:disabled {
  opacity: 0.5;
  cursor: not-allowed;
  background: var(--color-surface-elevated);
}

.form-input.error,
.form-textarea.error {
  border-color: var(--color-error);
}

.form-input.error:focus,
.form-textarea.error:focus {
  box-shadow: 0 0 0 3px rgba(255, 107, 107, 0.2);
}

.form-footer {
  display: flex;
  justify-content: space-between;
  align-items: center;
  min-height: 20px;
}

.error-text {
  font-size: 12px;
  color: var(--color-error);
  animation: shake 0.3s ease;
}

@keyframes shake {
  0%, 100% { transform: translateX(0); }
  25% { transform: translateX(-5px); }
  75% { transform: translateX(5px); }
}

.help-text {
  font-size: 12px;
  color: var(--color-text-muted);
}

.char-count {
  font-size: 12px;
  color: var(--color-text-muted);
  margin-left: auto;
}

/* 编辑器 */
.editor-tabs {
  display: flex;
  gap: 2px;
  background: var(--color-surface);
  border-radius: var(--radius-md) var(--radius-md) 0 0;
  padding: 4px;
  border: 1px solid var(--color-border);
  border-bottom: none;
}

.tab {
  display: flex;
  align-items: center;
  gap: 6px;
  padding: 8px 16px;
  background: transparent;
  border: none;
  border-radius: var(--radius-sm);
  color: var(--color-text-secondary);
  font-size: 13px;
  cursor: pointer;
  transition: all var(--transition);
}

.tab:hover {
  color: var(--color-text);
  background: var(--color-surface-hover);
}

.tab.active {
  color: var(--color-text);
  background: var(--color-surface-elevated);
}

.editor-container {
  border: 1px solid var(--color-border);
  border-radius: 0 0 var(--radius-md) var(--radius-md);
  overflow: hidden;
}

.form-textarea {
  width: 100%;
  border: none;
  border-radius: 0;
  min-height: 200px;
  font-family: 'SF Mono', 'Fira Code', 'Cascadia Code', monospace;
  font-size: 13px;
  line-height: 1.6;
  padding: var(--space-lg);
}

.form-textarea:focus {
  box-shadow: none;
}

.preview-area {
  padding: var(--space-lg);
  min-height: 200px;
  background: var(--color-surface);
}

.preview-area pre {
  font-family: 'SF Mono', 'Fira Code', 'Cascadia Code', monospace;
  font-size: 13px;
  line-height: 1.6;
  white-space: pre-wrap;
  word-break: break-word;
  color: var(--color-text);
  margin: 0;
}

/* 操作按钮 */
.form-actions {
  display: flex;
  justify-content: flex-end;
  gap: var(--space-md);
  padding-top: var(--space-lg);
  border-top: 1px solid var(--color-border);
}

.btn-primary:disabled {
  opacity: 0.6;
  cursor: not-allowed;
  transform: none;
}

/* 加载动画 */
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
</style>
