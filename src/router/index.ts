import { createRouter, createWebHistory } from 'vue-router';
import AgentListView from '@/views/AgentListView.vue';

const router = createRouter({
  history: createWebHistory(),
  routes: [
    {
      path: '/',
      name: 'agents',
      component: AgentListView,
    },
  ],
});

export default router;
