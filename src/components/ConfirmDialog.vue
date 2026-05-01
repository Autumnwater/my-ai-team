<script setup lang="ts">
import { watch } from 'vue';

const props = defineProps<{
  show: boolean;
  title: string;
  message: string;
  confirmText?: string;
  cancelText?: string;
}>();

const emit = defineEmits<{
  'update:show': [value: boolean];
  confirm: [];
  cancel: [];
}>();

watch(
  () => props.show,
  (val) => {
    if (val) {
      document.body.style.overflow = 'hidden';
    } else {
      document.body.style.overflow = '';
    }
  }
);

const handleConfirm = () => {
  emit('confirm');
  emit('update:show', false);
};

const handleCancel = () => {
  emit('cancel');
  emit('update:show', false);
};
</script>

<template>
  <Teleport to="body">
    <Transition name="dialog">
      <div v-if="show" class="dialog-overlay" @click.self="handleCancel">
        <div class="dialog">
          <div class="dialog-header">
            <div class="dialog-icon">⚠️</div>
            <h3>{{ title }}</h3>
          </div>

          <div class="dialog-body">
            <p>{{ message }}</p>
          </div>

          <div class="dialog-footer">
            <button class="btn btn-secondary" @click="handleCancel">
              {{ cancelText || '取消' }}
            </button>
            <button class="btn btn-danger" @click="handleConfirm">
              {{ confirmText || '确认' }}
            </button>
          </div>
        </div>
      </div>
    </Transition>
  </Teleport>
</template>

<style scoped>
.dialog-overlay {
  position: fixed;
  inset: 0;
  background: rgba(0, 0, 0, 0.6);
  backdrop-filter: blur(4px);
  display: flex;
  align-items: center;
  justify-content: center;
  z-index: 1000;
}

.dialog {
  background: var(--color-surface-elevated);
  border: 1px solid var(--color-border);
  border-radius: var(--radius-xl);
  width: 400px;
  max-width: 90vw;
  box-shadow: var(--shadow-lg);
  animation: dialogIn 0.25s ease;
}

@keyframes dialogIn {
  from {
    opacity: 0;
    transform: scale(0.95) translateY(10px);
  }
  to {
    opacity: 1;
    transform: scale(1) translateY(0);
  }
}

.dialog-header {
  display: flex;
  align-items: center;
  gap: var(--space-md);
  padding: var(--space-xl) var(--space-xl) var(--space-md);
}

.dialog-icon {
  font-size: 28px;
}

.dialog-header h3 {
  font-size: 18px;
  font-weight: 600;
}

.dialog-body {
  padding: 0 var(--space-xl) var(--space-xl);
}

.dialog-body p {
  font-size: 14px;
  color: var(--color-text-secondary);
  line-height: 1.6;
  padding-left: 44px;
}

.dialog-footer {
  display: flex;
  justify-content: flex-end;
  gap: var(--space-md);
  padding: var(--space-lg) var(--space-xl);
  border-top: 1px solid var(--color-border);
  background: var(--color-surface)88;
  border-radius: 0 0 var(--radius-xl) var(--radius-xl);
}

/* 过渡动画 */
.dialog-enter-active {
  transition: opacity 0.2s ease;
}

.dialog-leave-active {
  transition: opacity 0.15s ease;
}

.dialog-enter-from,
.dialog-leave-to {
  opacity: 0;
}

.dialog-enter-active .dialog {
  transition: transform 0.25s ease;
}

.dialog-leave-active .dialog {
  transition: transform 0.15s ease;
}

.dialog-enter-from .dialog {
  transform: scale(0.95) translateY(10px);
}

.dialog-leave-to .dialog {
  transform: scale(0.95) translateY(10px);
}
</style>
