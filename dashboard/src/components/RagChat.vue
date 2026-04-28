<script setup lang="ts">
import { ref } from 'vue'

interface Source {
  method: string
  path: string
  status: number
  latency_ms: number
  service: string
}

const question = ref('')
const answer = ref('')
const sources = ref<Source[]>([])
const loading = ref(false)
const error = ref<string | null>(null)

async function ask() {
  if (!question.value.trim() || loading.value) return
  
  loading.value = true
  error.value = null
  answer.value = ''
  sources.value = []
  
  try {
    const res = await fetch('/rag/query', {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ question: question.value }),
    })
    
    if (!res.ok) throw new Error('Failed to get response')
    
    const data = await res.json()
    answer.value = data.answer
    sources.value = data.sources || []
  } catch (e) {
    error.value = e instanceof Error ? e.message : 'Unknown error'
  } finally {
    loading.value = false
  }
}
</script>

<template>
  <div class="space-y-4">
    <form @submit.prevent="ask" class="flex gap-2">
      <input
        v-model="question"
        type="text"
        placeholder="Ask a question about your logs..."
        class="flex-1 border rounded px-4 py-2"
        :disabled="loading"
      />
      <button
        type="submit"
        :disabled="loading || !question.trim()"
        class="px-4 py-2 bg-blue-500 text-white rounded hover:bg-blue-600 disabled:opacity-50"
      >
        {{ loading ? 'Thinking...' : 'Ask' }}
      </button>
    </form>
    
    <div v-if="error" class="bg-red-50 text-red-600 p-4 rounded">
      {{ error }}
    </div>
    
    <div v-if="loading && !answer" class="flex items-center justify-center h-32">
      <span class="text-gray-500">Analyzing logs...</span>
    </div>
    
    <div v-if="answer" class="bg-white rounded shadow-sm p-4 space-y-4">
      <div>
        <h3 class="font-semibold text-gray-700">Answer</h3>
        <p class="mt-2 text-gray-800 whitespace-pre-wrap">{{ answer }}</p>
      </div>
      
      <div v-if="sources.length > 0">
        <h3 class="font-semibold text-gray-700">Sources</h3>
        <div class="mt-2 space-y-1">
          <div
            v-for="(source, i) in sources"
            :key="i"
            class="text-sm text-gray-600 bg-gray-50 rounded px-3 py-2"
          >
            {{ source.method }} {{ source.path }} → {{ source.status }} ({{ source.latency_ms }}ms) [{{ source.service }}]
          </div>
        </div>
      </div>
    </div>
    
    <div v-if="!loading && !answer && !error" class="bg-gray-50 rounded p-8 text-center text-gray-500">
      <p>Ask questions like:</p>
      <ul class="mt-2 space-y-1 text-sm">
        <li>"What errors happened recently?"</li>
        <li>"Which endpoint is the slowest?"</li>
        <li>"Show me auth service requests"</li>
      </ul>
    </div>
  </div>
</template>