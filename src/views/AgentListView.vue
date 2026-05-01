<script setup lang="ts">
import { ref, onMounted, computed } from 'vue';
import { useAgentStore } from '@/stores/agent';
import AgentCard from '@/components/AgentCard.vue';
import AgentForm from '@/components/AgentForm.vue';
import ConfirmDialog from '@/components/ConfirmDialog.vue';
import TemplateSelector from '@/components/TemplateSelector.vue';
import TaskPanel from '@/components/TaskPanel.vue';
import type { AgentConfig } from '@/types/agent';
import type { AgentTemplate } from '@/types/template';

const store = useAgentStore();
const selectedAgent = ref<AgentConfig | null>(null);
const isEditing = ref(false);
const isCreating = ref(false);
const isCreatingFromTemplate = ref(false);
const isTaskPanelOpen = ref(false);
const searchQuery = ref('');
const showDeleteDialog = ref(false);
const agentToDelete = ref<string | null>(null);
const templateData = ref<Partial<AgentConfig>>({});

const filteredAgents = computed(() => {
  if (!searchQuery.value) return store.agents;
  const query = searchQuery.value.toLowerCase();
  return store.agents.filter(
    (a) =>
      a.name.toLowerCase().includes(query) ||
      a.description.toLowerCase().includes(query)
  );
});

onMounted(() => {
  store.fetchAgents();
});

const handleSelect = (agent: AgentConfig) => {
  selectedAgent.value = agent;
  isEditing.value = false;
  isCreating.value = false;
  isCreatingFromTemplate.value = false;
  isTaskPanelOpen.value = false;
};

const handleCreate = () => {
  selectedAgent.value = null;
  isCreating.value = true;
  isEditing.value = false;
  isCreatingFromTemplate.value = false;
  isTaskPanelOpen.value = false;
  templateData.value = {};
};

const handleCreateFromTemplate = () => {
  selectedAgent.value = null;
  isCreating.value = false;
  isEditing.value = false;
  isCreatingFromTemplate.value = true;
  isTaskPanelOpen.value = false;
};

const handleTemplateSelect = (template: AgentTemplate) => {
  templateData.value = {
    name: template.name,
    description: template.description,
    model: template.model,
    systemPrompt: template.systemPrompt,
  };
  isCreatingFromTemplate.value = false;
  isCreating.value = true;
};

const handleEdit = () => {
  isEditing.value = true;
};

const handleOpenTask = () => {
  isTaskPanelOpen.value = true;
};

const handleCloseTask = () => {
  isTaskPanelOpen.value = false;
};

const handleCancel = () => {
  isEditing.value = false;
  isCreating.value = false;
  isCreatingFromTemplate.value = false;
  isTaskPanelOpen.value = false;
  templateData.value = {};
};

const handleSaved = async () => {
  isEditing.value = false;
  isCreating.value = false;
  templateData.value = {};
  await store.fetchAgents();
  if (selectedAgent.value) {
    selectedAgent.value = store.agents.find((a) => a.id === selectedAgent.value?.id) ?? null;
  }
};

const confirmDelete = (id: string) => {
  agentToDelete.value = id;
  showDeleteDialog.value = true;
};

const handleDeleteConfirmed = async () => {
  if (agentToDelete.value) {
    await store.deleteAgent(agentToDelete.value);
    if (selectedAgent.value?.id === agentToDelete.value) {
      selectedAgent.value = null;
    }
    agentToDelete.value = null;
  }
  showDeleteDialog.value = false;
};

const getModelIcon = (model: string) => {
  const icons: Record<string, string> = {
    sonnet: '⚡',
    opus: '🧠',
    haiku: '💨',
  };
  return icons[model] || '🤖';
};
</script>

<template>
  <div class="app-layout">
    <!-- 侧边栏 -->
    <aside class="sidebar">
      <div class="sidebar-brand">
        <div class="brand-icon">
          <span class="icon-robot">🤖</span>
        </div>
        <div class="brand-text">
          <h1>Agent Teams</h1>
          <span class="brand-subtitle">配置管理</span>
        </div>
      </div>

      <div class="sidebar-actions">
        <div class="search-box">
          <span class="search-icon">🔍</span>
          <input
            v-model="searchQuery"
            type="text"
            placeholder="搜索 Agent..."
            class="search-input"
          />
        </div>
        <div class="create-buttons">
          <button class="btn btn-secondary btn-create" @click="handleCreateFromTemplate">
            <span>📦</span>
            <span>从模板创建</span>
          </button>
          <button class="btn btn-primary btn-create" @click="handleCreate">
            <span class="btn-icon-text">+</span>
            <span>新建空白</span>
          </button>
        </div>
      </div>

      <div class="agent-list">
        <TransitionGroup name="list">
          <AgentCard
            v-for="agent in filteredAgents"
            :key="agent.id"
            :agent="agent"
            :selected="selectedAgent?.id === agent.id"
            @select="handleSelect"
            @delete="confirmDelete"
          />
        </TransitionGroup>

        <div v-if="filteredAgents.length === 0" class="empty-list">
          <div class="empty-icon">
            <span v-if="searchQuery">🔍</span>
            <span v-else>📭</span>
          </div>
          <p class="empty-title">{{ searchQuery ? '未找到匹配的 Agent' : '还没有 Agent' }}</p>
          <p class="empty-desc">{{ searchQuery ? '尝试其他关键词' : '点击上方按钮创建第一个 Agent' }}</p>
        </div>
      </div>

      <div class="sidebar-footer">
        <div class="agent-count">
          <span class="count-badge">{{ store.agents.length }}</span>
          <span>个 Agent</span>
        </div>
      </div>
    </aside>

    <!-- 主内容区 -->
    <main class="main-content">
      <!-- 模板选择模式 -->
      <Transition name="fade" mode="out-in">
        <div v-if="isCreatingFromTemplate" class="template-panel" key="template">
          <TemplateSelector
            @select="handleTemplateSelect"
            @close="handleCancel"
          />
        </div>

        <!-- 任务派发模式 -->
        <div v-else-if="isTaskPanelOpen && selectedAgent" class="task-panel-wrapper" key="task">
          <TaskPanel
            :agent="selectedAgent"
            @close="handleCloseTask"
          />
        </div>

        <!-- 新建模式 -->
        <div v-else-if="isCreating" class="content-panel" key="create">
          <div class="panel-header">
            <div class="panel-title-group">
              <span class="panel-icon">✨</span>
              <div>
                <h2>{{ templateData.name ? '从模板创建' : '创建新 Agent' }}</h2>
                <p class="panel-subtitle">
                  {{ templateData.name ? `基于 ${templateData.name} 模板` : '配置一个智能助手角色' }}
                </p>
              </div>
            </div>
            <button class="btn btn-ghost btn-icon" @click="handleCancel" title="取消">
              ✕
            </button>
          </div>
          <div class="panel-body">
            <AgentForm :initial-data="templateData" @saved="handleSaved" @cancel="handleCancel" />
          </div>
        </div>

        <!-- 详情/编辑模式 -->
        <div v-else-if="selectedAgent" class="content-panel" key="detail">
          <div class="panel-header">
            <div class="panel-title-group">
              <span class="panel-icon">{{ getModelIcon(selectedAgent.model) }}</span>
              <div>
                <h2>{{ selectedAgent.name }}</h2>
                <p class="panel-subtitle">{{ selectedAgent.description }}</p>
              </div>
            </div>
            <div class="panel-actions">
              <span :class="['badge', `badge-${selectedAgent.model}`]">
                {{ selectedAgent.model }}
              </span>
              <button
                v-if="!isEditing"
                class="btn btn-primary btn-sm"
                @click="handleOpenTask"
              >
                <span>🚀</span>
                <span>派发任务</span>
              </button>
              <button
                v-if="!isEditing"
                class="btn btn-secondary btn-sm"
                @click="handleEdit"
              >
                <span>✏️</span>
                <span>编辑</span>
              </button>
              <button
                v-if="!isEditing"
                class="btn btn-danger btn-sm"
                @click="confirmDelete(selectedAgent.id)"
              >
                <span>🗑️</span>
                <span>删除</span>
              </button>
            </div>
          </div>

          <div class="panel-body">
            <Transition name="fade" mode="out-in">
              <div v-if="isEditing" key="edit">
                <AgentForm :agent="selectedAgent" @saved="handleSaved" @cancel="handleCancel" />
              </div>
              <div v-else key="view" class="prompt-viewer">
                <div class="viewer-header">
                  <h3>系统提示词</h3>
                  <button class="btn btn-ghost btn-sm" @click="handleEdit">
                    <span>✏️</span>
                    <span>编辑</span>
                  </button>
                </div>
                <div class="viewer-content">
                  <pre>{{ selectedAgent.systemPrompt }}</pre>
                </div>
              </div>
            </Transition>
          </div>
        </div>

        <!-- 空状态 -->
        <div v-else class="empty-state" key="empty">
          <div class="empty-illustration">
            <div class="floating-icons">
              <span class="float-icon" style="--delay: 0s; --x: -40px; --y: -20px">🤖</span>
              <span class="float-icon" style="--delay: 0.5s; --x: 40px; --y: -30px">⚡</span>
              <span class="float-icon" style="--delay: 1s; --x: -20px; --y: 30px">🧠</span>
              <span class="float-icon" style="--delay: 1.5s; --x: 30px; --y: 20px">💬</span>
            </div>
            <div class="central-icon">🎯</div>
          </div>
          <h2>选择一个 Agent 查看详情</h2>
          <p>从左侧列表中选择，或创建一个新的 Agent</p>
          <div class="empty-actions">
            <button class="btn btn-secondary" @click="handleCreateFromTemplate">
              <span>📦</span>
              <span>从模板创建</span>
            </button>
            <button class="btn btn-primary" @click="handleCreate">
              <span>+</span>
              <span>新建空白</span>
            </button>
          </div>
        </div>
      </Transition>
    </main>

    <!-- 删除确认对话框 -->
    <ConfirmDialog
      v-model:show="showDeleteDialog"
      title="删除 Agent"
      message="确定要删除这个 Agent 吗？此操作不可撤销。"
      confirm-text="删除"
      cancel-text="取消"
      @confirm="handleDeleteConfirmed"
      @cancel="showDeleteDialog = false"
    />
  </div>
</template>

<style scoped>
.app-layout {
  display: flex;
  height: 100vh;
  overflow: hidden;
}

/* 侧边栏 */
.sidebar {
  width: 340px;
  background: var(--color-surface);
  border-right: 1px solid var(--color-border);
  display: flex;
  flex-direction: column;
  position: relative;
}

.sidebar::after {
  content: '';
  position: absolute;
  top: 0;
  right: 0;
  bottom: 0;
  width: 1px;
  background: linear-gradient(to bottom, var(--color-primary)33, transparent, var(--color-accent)33);
}

.sidebar-brand {
  display: flex;
  align-items: center;
  gap: var(--space-md);
  padding: var(--space-xl);
  border-bottom: 1px solid var(--color-border);
  background: linear-gradient(135deg, var(--color-primary)11, transparent);
}

.brand-icon {
  width: 44px;
  height: 44px;
  display: flex;
  align-items: center;
  justify-content: center;
  background: linear-gradient(135deg, var(--color-primary), var(--color-accent));
  border-radius: var(--radius-lg);
  font-size: 22px;
  box-shadow: 0 4px 12px rgba(108, 92, 231, 0.4);
}

.brand-text h1 {
  font-size: 18px;
  font-weight: 700;
  background: linear-gradient(135deg, var(--color-text), var(--color-primary-light));
  -webkit-background-clip: text;
  -webkit-text-fill-color: transparent;
  background-clip: text;
}

.brand-subtitle {
  font-size: 12px;
  color: var(--color-text-muted);
}

.sidebar-actions {
  padding: var(--space-lg);
  display: flex;
  flex-direction: column;
  gap: var(--space-md);
}

.search-box {
  position: relative;
}

.search-icon {
  position: absolute;
  left: 12px;
  top: 50%;
  transform: translateY(-50%);
  font-size: 14px;
  pointer-events: none;
}

.search-input {
  width: 100%;
  padding-left: 36px;
  background: var(--color-surface-elevated);
  border-color: transparent;
}

.search-input:focus {
  border-color: var(--color-primary);
}

.create-buttons {
  display: flex;
  gap: var(--space-sm);
}

.btn-create {
  flex: 1;
  justify-content: center;
  padding: 10px;
  font-size: 13px;
}

.btn-icon-text {
  font-size: 16px;
  font-weight: 600;
}

.agent-list {
  flex: 1;
  overflow-y: auto;
  padding: var(--space-sm);
}

.empty-list {
  text-align: center;
  padding: var(--space-3xl) var(--space-xl);
}

.empty-icon {
  font-size: 48px;
  margin-bottom: var(--space-lg);
  opacity: 0.6;
}

.empty-title {
  font-size: 15px;
  font-weight: 500;
  margin-bottom: var(--space-xs);
}

.empty-desc {
  font-size: 13px;
  color: var(--color-text-muted);
}

.sidebar-footer {
  padding: var(--space-lg) var(--space-xl);
  border-top: 1px solid var(--color-border);
  background: var(--color-surface-elevated);
}

.agent-count {
  display: flex;
  align-items: center;
  gap: var(--space-sm);
  font-size: 13px;
  color: var(--color-text-secondary);
}

.count-badge {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  width: 24px;
  height: 24px;
  background: var(--color-primary)33;
  color: var(--color-primary-light);
  border-radius: 12px;
  font-size: 12px;
  font-weight: 600;
}

/* 主内容区 */
.main-content {
  flex: 1;
  overflow-y: auto;
  background: var(--color-bg);
  position: relative;
}

.main-content::before {
  content: '';
  position: fixed;
  top: -50%;
  right: -20%;
  width: 600px;
  height: 600px;
  background: radial-gradient(circle, var(--color-primary)08 0%, transparent 70%);
  pointer-events: none;
}

.template-panel,
.task-panel-wrapper {
  height: 100%;
}

.content-panel {
  height: 100%;
  display: flex;
  flex-direction: column;
}

.panel-header {
  display: flex;
  align-items: flex-start;
  justify-content: space-between;
  padding: var(--space-2xl);
  border-bottom: 1px solid var(--color-border);
  background: var(--color-surface)88;
  backdrop-filter: blur(10px);
  position: sticky;
  top: 0;
  z-index: 10;
}

.panel-title-group {
  display: flex;
  align-items: flex-start;
  gap: var(--space-lg);
}

.panel-icon {
  font-size: 32px;
  line-height: 1;
}

.panel-title-group h2 {
  font-size: 22px;
  font-weight: 600;
  margin-bottom: var(--space-xs);
}

.panel-subtitle {
  font-size: 14px;
  color: var(--color-text-secondary);
}

.panel-actions {
  display: flex;
  align-items: center;
  gap: var(--space-md);
  flex-shrink: 0;
}

.panel-body {
  flex: 1;
  padding: var(--space-2xl);
  overflow-y: auto;
}

/* 提示词查看器 */
.prompt-viewer {
  animation: fadeIn var(--transition) ease;
}

.viewer-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  margin-bottom: var(--space-lg);
}

.viewer-header h3 {
  font-size: 16px;
  font-weight: 500;
  color: var(--color-text-secondary);
}

.viewer-content {
  background: var(--color-surface);
  border: 1px solid var(--color-border);
  border-radius: var(--radius-lg);
  overflow: hidden;
}

.viewer-content pre {
  padding: var(--space-xl);
  font-family: 'SF Mono', 'Fira Code', 'Cascadia Code', monospace;
  font-size: 13px;
  line-height: 1.8;
  white-space: pre-wrap;
  word-break: break-word;
  color: var(--color-text);
  margin: 0;
}

/* 空状态 */
.empty-state {
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  height: 100%;
  text-align: center;
  padding: var(--space-3xl);
}

.empty-illustration {
  position: relative;
  width: 160px;
  height: 160px;
  margin-bottom: var(--space-2xl);
}

.floating-icons {
  position: absolute;
  inset: 0;
}

.float-icon {
  position: absolute;
  top: 50%;
  left: 50%;
  font-size: 28px;
  animation: float 3s ease-in-out infinite;
  animation-delay: var(--delay);
}

@keyframes float {
  0%, 100% { transform: translate(var(--x), var(--y)) scale(1); opacity: 0.6; }
  50% { transform: translate(calc(var(--x) * 1.2), calc(var(--y) * 1.2)) scale(1.1); opacity: 1; }
}

.central-icon {
  position: absolute;
  top: 50%;
  left: 50%;
  transform: translate(-50%, -50%);
  font-size: 64px;
  filter: drop-shadow(0 4px 12px rgba(0, 0, 0, 0.3));
}

.empty-state h2 {
  font-size: 20px;
  font-weight: 600;
  margin-bottom: var(--space-sm);
}

.empty-state p {
  font-size: 14px;
  color: var(--color-text-secondary);
  margin-bottom: var(--space-xl);
}

.empty-actions {
  display: flex;
  gap: var(--space-md);
}

/* 动画 */
.list-enter-active {
  animation: slideIn var(--transition) ease;
}

.list-leave-active {
  animation: slideIn var(--transition) ease reverse;
}

.fade-enter-active,
.fade-leave-active {
  transition: opacity var(--transition);
}

.fade-enter-from,
.fade-leave-to {
  opacity: 0;
}
</style>
