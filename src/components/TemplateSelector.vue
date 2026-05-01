<script setup lang="ts">
import { ref, computed, onMounted } from 'vue';
import type { AgentTemplate, TemplateCategory } from '@/types/template';
import rawTemplateData from '@/../templates/agent-templates.json';

const templateData = rawTemplateData as {
  version: string;
  templates: AgentTemplate[];
  categories: TemplateCategory[];
};

const emit = defineEmits<{
  select: [template: AgentTemplate];
  close: [];
}>();

const categories = ref<TemplateCategory[]>([]);
const templates = ref<AgentTemplate[]>([]);
const selectedCategory = ref<string>('all');
const searchQuery = ref('');

onMounted(() => {
  categories.value = templateData.categories;
  templates.value = templateData.templates;
});

const filteredTemplates = computed(() => {
  let result = templates.value;

  if (selectedCategory.value !== 'all') {
    result = result.filter((t) => t.category === selectedCategory.value);
  }

  if (searchQuery.value) {
    const query = searchQuery.value.toLowerCase();
    result = result.filter(
      (t) =>
        t.name.toLowerCase().includes(query) ||
        t.description.toLowerCase().includes(query) ||
        t.tags.some((tag) => tag.includes(query))
    );
  }

  return result;
});

const handleSelect = (template: AgentTemplate) => {
  emit('select', template);
};

const getModelBadgeClass = (model: string) => {
  return `badge-${model}`;
};
</script>

<template>
  <div class="template-selector">
    <div class="selector-header">
      <div class="header-title">
        <span class="title-icon">📦</span>
        <div>
          <h2>选择角色模板</h2>
          <p>从预设模板快速创建 Agent</p>
        </div>
      </div>
      <button class="btn btn-ghost btn-icon" @click="$emit('close')">
        ✕
      </button>
    </div>

    <div class="selector-toolbar">
      <div class="search-box">
        <span class="search-icon">🔍</span>
        <input
          v-model="searchQuery"
          type="text"
          placeholder="搜索角色..."
          class="search-input"
        />
      </div>

      <div class="category-tabs">
        <button
          :class="['category-tab', { active: selectedCategory === 'all' }]"
          @click="selectedCategory = 'all'"
        >
          全部
        </button>
        <button
          v-for="cat in categories"
          :key="cat.id"
          :class="['category-tab', { active: selectedCategory === cat.id }]"
          @click="selectedCategory = cat.id"
        >
          <span>{{ cat.icon }}</span>
          <span>{{ cat.name }}</span>
        </button>
      </div>
    </div>

    <div class="template-grid">
      <div
        v-for="template in filteredTemplates"
        :key="template.id"
        class="template-card"
        @click="handleSelect(template)"
      >
        <div class="card-icon">{{ template.icon }}</div>
        <div class="card-content">
          <div class="card-header">
            <h3>{{ template.name }}</h3>
            <span :class="['badge', getModelBadgeClass(template.model)]">
              {{ template.model }}
            </span>
          </div>
          <p class="card-desc">{{ template.description }}</p>
          <div class="card-tags">
            <span v-for="tag in template.tags" :key="tag" class="tag">
              {{ tag }}
            </span>
          </div>
        </div>
        <div class="card-action">
          <span class="action-icon">→</span>
        </div>
      </div>

      <div v-if="filteredTemplates.length === 0" class="empty-result">
        <span class="empty-icon">🔍</span>
        <p>未找到匹配的角色模板</p>
      </div>
    </div>
  </div>
</template>

<style scoped>
.template-selector {
  display: flex;
  flex-direction: column;
  height: 100%;
  background: var(--color-bg);
}

.selector-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: var(--space-xl) var(--space-2xl);
  border-bottom: 1px solid var(--color-border);
  background: var(--color-surface);
}

.header-title {
  display: flex;
  align-items: center;
  gap: var(--space-md);
}

.title-icon {
  font-size: 28px;
}

.header-title h2 {
  font-size: 18px;
  font-weight: 600;
}

.header-title p {
  font-size: 13px;
  color: var(--color-text-secondary);
}

.selector-toolbar {
  padding: var(--space-lg) var(--space-2xl);
  background: var(--color-surface);
  border-bottom: 1px solid var(--color-border);
}

.search-box {
  position: relative;
  margin-bottom: var(--space-md);
}

.search-icon {
  position: absolute;
  left: 12px;
  top: 50%;
  transform: translateY(-50%);
  font-size: 14px;
}

.search-input {
  width: 100%;
  padding-left: 36px;
}

.category-tabs {
  display: flex;
  gap: var(--space-sm);
  overflow-x: auto;
  padding-bottom: var(--space-xs);
}

.category-tab {
  display: flex;
  align-items: center;
  gap: 6px;
  padding: 8px 14px;
  background: var(--color-surface-elevated);
  border: 1px solid transparent;
  border-radius: var(--radius-md);
  color: var(--color-text-secondary);
  font-size: 13px;
  white-space: nowrap;
  cursor: pointer;
  transition: all var(--transition);
}

.category-tab:hover {
  background: var(--color-surface-hover);
  color: var(--color-text);
}

.category-tab.active {
  background: var(--color-primary)22;
  border-color: var(--color-primary);
  color: var(--color-primary-light);
}

.template-grid {
  flex: 1;
  overflow-y: auto;
  padding: var(--space-xl) var(--space-2xl);
  display: flex;
  flex-direction: column;
  gap: var(--space-md);
}

.template-card {
  display: flex;
  align-items: center;
  gap: var(--space-lg);
  padding: var(--space-lg);
  background: var(--color-surface);
  border: 1px solid var(--color-border);
  border-radius: var(--radius-lg);
  cursor: pointer;
  transition: all var(--transition);
}

.template-card:hover {
  background: var(--color-surface-elevated);
  border-color: var(--color-primary);
  transform: translateX(4px);
  box-shadow: var(--shadow-md);
}

.card-icon {
  font-size: 32px;
  width: 56px;
  height: 56px;
  display: flex;
  align-items: center;
  justify-content: center;
  background: var(--color-surface-elevated);
  border-radius: var(--radius-lg);
  flex-shrink: 0;
}

.template-card:hover .card-icon {
  background: var(--color-primary)22;
}

.card-content {
  flex: 1;
  min-width: 0;
}

.card-header {
  display: flex;
  align-items: center;
  gap: var(--space-sm);
  margin-bottom: var(--space-xs);
}

.card-header h3 {
  font-size: 15px;
  font-weight: 600;
}

.badge {
  padding: 2px 8px;
  border-radius: 10px;
  font-size: 10px;
  font-weight: 600;
  text-transform: uppercase;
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

.card-desc {
  font-size: 13px;
  color: var(--color-text-secondary);
  margin-bottom: var(--space-sm);
}

.card-tags {
  display: flex;
  gap: var(--space-xs);
  flex-wrap: wrap;
}

.tag {
  padding: 2px 8px;
  background: var(--color-surface-hover);
  border-radius: var(--radius-sm);
  font-size: 11px;
  color: var(--color-text-muted);
}

.card-action {
  width: 32px;
  height: 32px;
  display: flex;
  align-items: center;
  justify-content: center;
  background: var(--color-surface-elevated);
  border-radius: var(--radius-md);
  color: var(--color-text-muted);
  flex-shrink: 0;
  transition: all var(--transition);
}

.template-card:hover .card-action {
  background: var(--color-primary);
  color: white;
  transform: translateX(4px);
}

.empty-result {
  text-align: center;
  padding: var(--space-3xl);
  color: var(--color-text-secondary);
}

.empty-icon {
  font-size: 48px;
  display: block;
  margin-bottom: var(--space-md);
  opacity: 0.5;
}
</style>
