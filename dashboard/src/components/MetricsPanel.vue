<script setup lang="ts">
import { ref, onMounted, computed } from 'vue'
import { Line } from 'vue-chartjs'
import {
  Chart as ChartJS,
  CategoryScale,
  LinearScale,
  PointElement,
  LineElement,
  Title,
  Tooltip,
  Legend,
  Filler
} from 'chart.js'

ChartJS.register(
  CategoryScale,
  LinearScale,
  PointElement,
  LineElement,
  Title,
  Tooltip,
  Legend,
  Filler
)

interface Metrics {
  request_count: number
  error_count: number
  error_rate: number
  latency_p50: number
  latency_p95: number
  latency_p99: number
  avg_latency: number
  by_service: Record<string, { requests: number; errors: number }>
}

const metrics = ref<Metrics | null>(null)
const loading = ref(true)
const error = ref<string | null>(null)

const chartData = computed(() => {
  if (!metrics.value) return null
  
  const services = Object.keys(metrics.value.by_service)
  const requests = services.map(s => metrics.value!.by_service[s].requests)
  const errors = services.map(s => metrics.value!.by_service[s].errors)
  
  return {
    labels: services,
    datasets: [
      {
        label: 'Requests',
        data: requests,
        borderColor: '#3B82F6',
        backgroundColor: '#3B82F620',
        fill: true,
      },
      {
        label: 'Errors',
        data: errors,
        borderColor: '#EF4444',
        backgroundColor: '#EF444420',
        fill: true,
      },
    ],
  }
})

const chartOptions = {
  responsive: true,
  maintainAspectRatio: false,
  plugins: {
    legend: { position: 'top' as const },
  },
  scales: {
    y: { beginAtZero: true },
  },
}

async function fetchMetrics() {
  loading.value = true
  error.value = null
  
  try {
    const res = await fetch('/api/metrics')
    if (!res.ok) throw new Error('Failed to fetch metrics')
    metrics.value = await res.json()
  } catch (e) {
    error.value = e instanceof Error ? e.message : 'Unknown error'
  } finally {
    loading.value = false
  }
}

onMounted(() => {
  fetchMetrics()
  setInterval(fetchMetrics, 5000)
})
</script>

<template>
  <div class="space-y-6">
    <div v-if="loading && !metrics" class="flex items-center justify-center h-64">
      <span class="text-gray-500">Loading metrics...</span>
    </div>
    
    <div v-else-if="error" class="bg-red-50 text-red-600 p-4 rounded">
      {{ error }}
    </div>
    
    <template v-else-if="metrics">
      <div class="grid grid-cols-1 md:grid-cols-4 gap-4">
        <div class="bg-white p-4 rounded shadow-sm">
          <div class="text-sm text-gray-500">Total Requests</div>
          <div class="text-2xl font-bold">{{ metrics.request_count.toLocaleString() }}</div>
        </div>
        
        <div class="bg-white p-4 rounded shadow-sm">
          <div class="text-sm text-gray-500">Errors</div>
          <div class="text-2xl font-bold text-red-600">{{ metrics.error_count.toLocaleString() }}</div>
        </div>
        
        <div class="bg-white p-4 rounded shadow-sm">
          <div class="text-sm text-gray-500">Error Rate</div>
          <div class="text-2xl font-bold" :class="metrics.error_rate > 0.05 ? 'text-red-600' : 'text-green-600'">
            {{ (metrics.error_rate * 100).toFixed(1) }}%
          </div>
        </div>
        
        <div class="bg-white p-4 rounded shadow-sm">
          <div class="text-sm text-gray-500">Avg Latency</div>
          <div class="text-2xl font-bold">{{ metrics.avg_latency.toFixed(0) }}ms</div>
        </div>
      </div>
      
      <div class="bg-white p-4 rounded shadow-sm">
        <h3 class="text-lg font-semibold mb-4">Requests by Service</h3>
        <div class="h-64">
          <Line v-if="chartData" :data="chartData" :options="chartOptions" />
        </div>
      </div>
      
      <div class="grid grid-cols-3 gap-4">
        <div class="bg-white p-4 rounded shadow-sm">
          <div class="text-sm text-gray-500">p50 Latency</div>
          <div class="text-xl font-semibold">{{ metrics.latency_p50.toFixed(0) }}ms</div>
        </div>
        <div class="bg-white p-4 rounded shadow-sm">
          <div class="text-sm text-gray-500">p95 Latency</div>
          <div class="text-xl font-semibold">{{ metrics.latency_p95.toFixed(0) }}ms</div>
        </div>
        <div class="bg-white p-4 rounded shadow-sm">
          <div class="text-sm text-gray-500">p99 Latency</div>
          <div class="text-xl font-semibold">{{ metrics.latency_p99.toFixed(0) }}ms</div>
        </div>
      </div>
    </template>
  </div>
</template>