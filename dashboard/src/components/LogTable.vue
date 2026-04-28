<script setup lang="ts">
import { ref, onMounted, watch } from 'vue'

interface LogEntry {
  id: number
  timestamp: string
  service: string
  method: string
  path: string
  status: number
  latency_ms: number
  upstream: string
  client_ip: string
  request_id: string
}

const logs = ref<LogEntry[]>([])
const loading = ref(true)
const error = ref<string | null>(null)

const limit = ref(50)
const offset = ref(0)
const serviceFilter = ref('')
const statusFilter = ref<number | ''>('')

const statusCodes = [200, 201, 204, 400, 401, 403, 404, 429, 500, 502, 503]

async function fetchLogs() {
  loading.value = true
  error.value = null
  
  try {
    const params = new URLSearchParams({
      limit: limit.value.toString(),
      offset: offset.value.toString(),
    })
    
    if (serviceFilter.value) params.set('service', serviceFilter.value)
    if (statusFilter.value) params.set('status', statusFilter.value.toString())
    
    const res = await fetch(`/api/logs?${params}`)
    if (!res.ok) throw new Error('Failed to fetch logs')
    logs.value = await res.json()
  } catch (e) {
    error.value = e instanceof Error ? e.message : 'Unknown error'
  } finally {
    loading.value = false
  }
}

function prevPage() {
  offset.value = Math.max(0, offset.value - limit.value)
}

function nextPage() {
  offset.value += limit.value
}

function formatTime(timestamp: string) {
  return new Date(timestamp).toLocaleString()
}

function statusClass(status: number) {
  if (status < 300) return 'text-green-600 bg-green-50'
  if (status < 400) return 'text-yellow-600 bg-yellow-50'
  return 'text-red-600 bg-red-50'
}

watch([limit, serviceFilter, statusFilter], fetchLogs)

onMounted(fetchLogs)
</script>

<template>
  <div class="space-y-4">
    <div class="flex flex-wrap gap-4 items-center">
      <select v-model="serviceFilter" class="border rounded px-3 py-2">
        <option value="">All Services</option>
        <option value="api">api</option>
        <option value="auth">auth</option>
      </select>
      
      <select v-model="statusFilter" class="border rounded px-3 py-2">
        <option value="">All Status</option>
        <option v-for="code in statusCodes" :key="code" :value="code">
          {{ code }}
        </option>
      </select>
      
      <select v-model="limit" class="border rounded px-3 py-2">
        <option :value="25">25 per page</option>
        <option :value="50">50 per page</option>
        <option :value="100">100 per page</option>
      </select>
    </div>
    
    <div v-if="loading && !logs.length" class="flex items-center justify-center h-64">
      <span class="text-gray-500">Loading logs...</span>
    </div>
    
    <div v-else-if="error" class="bg-red-50 text-red-600 p-4 rounded">
      {{ error }}
    </div>
    
    <div v-else-if="logs.length === 0" class="bg-white rounded shadow-sm p-8 text-center text-gray-500">
      No logs found
    </div>
    
    <template v-else>
      <div class="bg-white rounded shadow-sm overflow-hidden">
        <table class="w-full">
          <thead class="bg-gray-50 border-b">
            <tr>
              <th class="px-4 py-3 text-left text-sm font-medium text-gray-500">Time</th>
              <th class="px-4 py-3 text-left text-sm font-medium text-gray-500">Service</th>
              <th class="px-4 py-3 text-left text-sm font-medium text-gray-500">Method</th>
              <th class="px-4 py-3 text-left text-sm font-medium text-gray-500">Path</th>
              <th class="px-4 py-3 text-left text-sm font-medium text-gray-500">Status</th>
              <th class="px-4 py-3 text-left text-sm font-medium text-gray-500">Latency</th>
              <th class="px-4 py-3 text-left text-sm font-medium text-gray-500">Client</th>
            </tr>
          </thead>
          <tbody class="divide-y">
            <tr v-for="log in logs" :key="log.id" class="hover:bg-gray-50">
              <td class="px-4 py-2 text-sm text-gray-500 whitespace-nowrap">
                {{ formatTime(log.timestamp) }}
              </td>
              <td class="px-4 py-2 text-sm">{{ log.service }}</td>
              <td class="px-4 py-2 text-sm font-mono">{{ log.method }}</td>
              <td class="px-4 py-2 text-sm font-mono truncate max-w-xs">{{ log.path }}</td>
              <td class="px-4 py-2 text-sm">
                <span :class="['px-2 py-1 rounded text-xs font-medium', statusClass(log.status)]">
                  {{ log.status }}
                </span>
              </td>
              <td class="px-4 py-2 text-sm text-gray-600">{{ log.latency_ms }}ms</td>
              <td class="px-4 py-2 text-sm text-gray-500 font-mono">{{ log.client_ip }}</td>
            </tr>
          </tbody>
        </table>
      </div>
      
      <div class="flex justify-between items-center">
        <button
          @click="prevPage"
          :disabled="offset === 0"
          class="px-4 py-2 bg-white border rounded disabled:opacity-50"
        >
          Previous
        </button>
        <span class="text-sm text-gray-500">Showing {{ offset + 1 }}-{{ offset + logs.length }}</span>
        <button
          @click="nextPage"
          :disabled="logs.length < limit"
          class="px-4 py-2 bg-white border rounded disabled:opacity-50"
        >
          Next
        </button>
      </div>
    </template>
  </div>
</template>