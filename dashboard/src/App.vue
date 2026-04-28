<script setup lang="ts">
import { ref, onMounted, onUnmounted } from 'vue'
import MetricsPanel from './components/MetricsPanel.vue'
import LogTable from './components/LogTable.vue'
import RagChat from './components/RagChat.vue'

const activeTab = ref('metrics')
const health = ref<{status: string, version: string} | null>(null)

const tabs = [
  { id: 'metrics', label: 'Metrics' },
  { id: 'logs', label: 'Logs' },
  { id: 'chat', label: 'RAG Chat' },
]

async function checkHealth() {
  try {
    const res = await fetch('/api/health')
    health.value = await res.json()
  } catch {
    health.value = { status: 'unavailable', version: '0.0.0' }
  }
}

let interval: number
onMounted(() => {
  checkHealth()
  interval = window.setInterval(checkHealth, 30000)
})

onUnmounted(() => {
  clearInterval(interval)
})
</script>

<template>
  <div class="min-h-screen bg-gray-50">
    <header class="bg-white shadow-sm border-b">
      <div class="max-w-7xl mx-auto px-4 py-4 flex justify-between items-center">
        <h1 class="text-2xl font-bold text-gray-800">Reversa</h1>
        <div class="flex items-center gap-4">
          <span v-if="health" class="text-sm text-gray-500">
            {{ health.status }} ({{ health.version }})
          </span>
        </div>
      </div>
      <nav class="max-w-7xl mx-auto px-4">
        <div class="flex gap-1">
          <button
            v-for="tab in tabs"
            :key="tab.id"
            @click="activeTab = tab.id"
            :class="[
              'px-4 py-2 text-sm font-medium rounded-t transition-colors',
              activeTab === tab.id
                ? 'bg-blue-500 text-white'
                : 'text-gray-600 hover:text-gray-800 hover:bg-gray-100'
            ]"
          >
            {{ tab.label }}
          </button>
        </div>
      </nav>
    </header>

    <main class="max-w-7xl mx-auto px-4 py-6">
      <MetricsPanel v-if="activeTab === 'metrics'" />
      <LogTable v-else-if="activeTab === 'logs'" />
      <RagChat v-else-if="activeTab === 'chat'" />
    </main>
  </div>
</template>