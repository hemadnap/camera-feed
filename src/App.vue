<template>
  <header
    class="flex flex-col justify-between items-center gap-6 w-full px-6 py-4 border-b border-primary shadow-sm"
  >
    <div class="flex flex-row justify-between items-center w-full">
      <h1 class="text-xl font-bold text-gray-900">Camera Feed Processing</h1>

      <div class="flex flex-col space-y-2">
        <!-- Camera Controls -->
        <div class="flex justify-center space-x-4">
          <button
            @click="startCamera"
            :disabled="isStreaming"
            class="px-6 py-1.5 bg-success-500 text-white rounded-lg hover:bg-success-600 disabled:bg-secondary-400 focus:outline-none focus:ring-2 focus:ring-success-500 focus:ring-offset-2 transition-colors shadow-sm"
          >
            Start Camera
          </button>
          <button
            @click="stopCamera"
            :disabled="!isStreaming"
            class="px-6 py-1.5 bg-danger-500 text-white rounded-lg hover:bg-danger-600 disabled:bg-secondary-400 focus:outline-none focus:ring-2 focus:ring-danger-500 focus:ring-offset-2 transition-colors shadow-sm"
          >
            Stop Camera
          </button>
        </div>
      </div>
    </div>

    <!-- Processing Options -->
    <div class="border border-gray-900 px-6 py-6 w-full max-w-6xl rounded-lg shadow-sm">
      <h3 class="text-lg font-medium text-gray-800 mb-6">Processing Options</h3>
      
      <!-- Basic Settings -->
      <div class="grid grid-cols-1 md:grid-cols-3 gap-4 mb-6">
        <div class="flex items-center space-x-2">
          <label class="text-gray-700 text-sm">Quality:</label>
          <input
            type="range"
            v-model="qualitySliderValue"
            @input="onQualitySliderChange"
            min="10"
            max="100"
            class="flex-1 accent-primary-500"
          />
          <span class="text-gray-600 text-sm w-12">{{ qualitySliderValue }}%</span>
        </div>

        <div class="flex items-center space-x-2">
          <label class="text-gray-700 text-sm">Size:</label>
          <select
            v-model="processingOptions.resize_width"
            @change="updateHeight"
            class="text-sm border border-gray-300 rounded px-2 py-1 focus:border-primary-500 focus:ring-1 focus:ring-primary-500"
          >
            <option :value="160">160x120 (Fast)</option>
            <option :value="320">320x240 (Normal)</option>
            <option :value="640">640x480 (High)</option>
            <option :value="1280">1280x720 (HD)</option>
          </select>
          <span class="text-gray-500 text-xs">{{ processingOptions.resize_width }}x{{ processingOptions.resize_height }}</span>
        </div>

        <div class="flex items-center space-x-2">
          <button
            @click="resetFilters"
            class="px-3 py-1 bg-secondary-500 text-white rounded hover:bg-secondary-600 text-sm"
          >
            Reset Filters
          </button>
        </div>
      </div>

      <!-- Color & Brightness Controls -->
      <div class="grid grid-cols-1 md:grid-cols-2 gap-4 mb-4">
        <div class="flex items-center space-x-2">
          <label class="text-gray-700 text-sm">Brightness:</label>
          <input
            type="range"
            v-model="brightnessSliderValue"
            @input="onBrightnessSliderChange"
            min="-100"
            max="100"
            class="flex-1 accent-primary-500"
          />
          <span class="text-gray-600 text-sm w-12">{{ brightnessSliderValue }}</span>
        </div>

        <div class="flex items-center space-x-2">
          <label class="text-gray-700 text-sm">Contrast:</label>
          <input
            type="range"
            v-model="contrastSliderValue"
            @input="onContrastSliderChange"
            min="-100"
            max="100"
            class="flex-1 accent-primary-500"
          />
          <span class="text-gray-600 text-sm w-12">{{ contrastSliderValue }}</span>
        </div>
      </div>

      <!-- Filter Checkboxes -->
      <div class="grid grid-cols-2 md:grid-cols-5 gap-3">
        <label class="flex items-center space-x-2">
          <input
            type="checkbox"
            v-model="processingOptions.apply_grayscale"
            class="rounded border-gray-300 text-primary-600 focus:ring-primary-500"
          />
          <span class="text-gray-700 text-sm">Grayscale</span>
        </label>

        <label class="flex items-center space-x-2">
          <input
            type="checkbox"
            v-model="processingOptions.apply_sepia"
            class="rounded border-gray-300 text-primary-600 focus:ring-primary-500"
          />
          <span class="text-gray-700 text-sm">Sepia</span>
        </label>

        <label class="flex items-center space-x-2">
          <input
            type="checkbox"
            v-model="processingOptions.apply_invert"
            class="rounded border-gray-300 text-primary-600 focus:ring-primary-500"
          />
          <span class="text-gray-700 text-sm">Invert</span>
        </label>

        <label class="flex items-center space-x-2">
          <input
            type="checkbox"
            v-model="processingOptions.apply_blur"
            class="rounded border-gray-300 text-primary-600 focus:ring-primary-500"
          />
          <span class="text-gray-700 text-sm">Blur</span>
        </label>

        <label class="flex items-center space-x-2">
          <input
            type="checkbox"
            v-model="processingOptions.apply_edge_detection"
            class="rounded border-gray-300 text-primary-600 focus:ring-primary-500"
          />
          <span class="text-gray-700 text-sm">Edge Detection</span>
        </label>
      </div>

      <!-- Performance Tips for HD resolution -->
      <div class="mt-4 p-3 bg-warning-50 rounded-lg border border-warning-200">
        <h4 class="text-sm font-medium text-warning-800 mb-2">📊 HD Performance Info:</h4>
        <ul class="text-xs text-warning-700 space-y-1">
          <li>• <strong>Current Resolution:</strong> {{ processingOptions.resize_width }}x{{ processingOptions.resize_height }}</li>
          <li>• <strong>Available Filters:</strong> Grayscale, Sepia, Invert, Brightness/Contrast work at all resolutions</li>
          <li>• <strong>Heavy Filters:</strong> Blur and Edge Detection only work at 160x120 or smaller</li>
          <li>• <strong>Tip:</strong> Use 320x240 for filter experimentation, HD for final output</li>
        </ul>
      </div>
    </div>
  </header>

<!-- Camera Feed -->
  <main class="flex flex-col items-center justify-center p-4 w-full h-full">
      <!-- Camera Feed Section -->
        <!-- Camera Display -->
          <div class="relative w-full max-w-6xl flex items-center justify-center">
            <div
              v-if="!cameraFrame"
              class="w-full h-80 border-2 border-gray-300 bg-gray-100 rounded-lg flex items-center justify-center"
            >
              <div class="text-center">
                <div class="text-6xl text-gray-400 mb-4">📷</div>
                <p class="text-lg text-gray-500">
                  {{ isStreaming ? 'Loading camera...' : 'Camera feed will appear here' }}
                </p>
              </div>
            </div>
            <img
              v-if="cameraFrame"
              :src="cameraFrame"
              alt="Camera feed"
              class="max-w-full max-h-[65vh] rounded-lg shadow-lg border border-gray-200"
            />
            <div v-if="isStreaming" class="absolute top-4 right-4 space-y-2">
              <div class="bg-danger-500 text-white px-3 py-1 rounded-full text-sm font-medium">LIVE</div>
              <div class="bg-info-500 text-white px-3 py-1 rounded-full text-sm font-medium">
                {{ fps }} FPS
              </div>
            </div>
          </div>
  </main>
</template>

<script setup lang="ts">
import { ref, onMounted, watch } from 'vue'
import { invoke } from '@tauri-apps/api/core'

const greetMsg = ref('')
const name = ref('')
const isStreaming = ref(false)
const cameraFrame = ref('')
const isCapturing = ref(false)
const frameCount = ref(0)
const fps = ref(0)
const processingOptions = ref({
  apply_edge_detection: false,
  apply_blur: false,
  apply_grayscale: false,
  apply_sepia: false,
  apply_invert: false,
  brightness: 0.0,
  contrast: 0.0,
  resize_width: 1280, // HD default for high quality
  resize_height: 720,
  jpeg_quality: 75 // Higher quality, M1 can handle it
})

// Separate slider values to prevent rapid updates  
const qualitySliderValue = ref(75) // Higher default quality for M1
const brightnessSliderValue = ref(0) // -100 to 100
const contrastSliderValue = ref(0) // -100 to 100

// Handle slider changes with lighter throttling for quality (quality changes don't affect processing much)
let qualityUpdateTimeout: number | null = null
function onQualitySliderChange() {
  if (qualityUpdateTimeout) clearTimeout(qualityUpdateTimeout)
  
  // Much lighter throttling for quality changes since they only affect JPEG encoding
  qualityUpdateTimeout = setTimeout(() => {
    processingOptions.value.jpeg_quality = qualitySliderValue.value
    console.log('Frontend: Quality updated to:', qualitySliderValue.value)
  }, 100) // Much faster response for quality changes
}

let brightnessUpdateTimeout: number | null = null
function onBrightnessSliderChange() {
  if (brightnessUpdateTimeout) clearTimeout(brightnessUpdateTimeout)
  
  // Lighter throttling for brightness changes
  brightnessUpdateTimeout = setTimeout(() => {
    processingOptions.value.brightness = brightnessSliderValue.value
    console.log('Frontend: Brightness updated to:', brightnessSliderValue.value)
  }, 200) // Faster response
}

let contrastUpdateTimeout: number | null = null
function onContrastSliderChange() {
  if (contrastUpdateTimeout) clearTimeout(contrastUpdateTimeout)
  
  // Lighter throttling for contrast changes
  contrastUpdateTimeout = setTimeout(() => {
    processingOptions.value.contrast = contrastSliderValue.value
    console.log('Frontend: Contrast updated to:', contrastSliderValue.value)
  }, 200) // Faster response
}

function resetFilters() {
  processingOptions.value.apply_edge_detection = false
  processingOptions.value.apply_blur = false
  processingOptions.value.apply_grayscale = false
  processingOptions.value.apply_sepia = false
  processingOptions.value.apply_invert = false
  processingOptions.value.brightness = 0.0
  processingOptions.value.contrast = 0.0
  brightnessSliderValue.value = 0
  contrastSliderValue.value = 0
  console.log('Frontend: All filters reset')
}

// Watch for processing option changes (simplified)
watch(
  processingOptions,
  (newOptions: any) => {
    // Only log significant changes to avoid spam
    if (newOptions.apply_edge_detection !== undefined) {
      console.log('Frontend: Processing options updated')
    }
  },
  { deep: true }
)

async function greet() {
  greetMsg.value = await invoke('greet', { name: name.value })
}

async function startCamera() {
  try {
    await invoke('start_camera')
    isStreaming.value = true
    frameCount.value = 0

    // Start FPS counter
    setInterval(() => {
      const currentFps = frameCount.value
      fps.value = currentFps
      console.log('Frontend: FPS update - frameCount this second:', currentFps)
      frameCount.value = 0
    }, 1000)

    // Start capturing frames
    captureLoop()
  } catch (error) {
    console.error('Failed to start camera:', error)
  }
}

async function stopCamera() {
  try {
    await invoke('stop_camera')
    isStreaming.value = false
  } catch (error) {
    console.error('Failed to stop camera:', error)
  }
}

async function captureFrame() {
  if (isCapturing.value || !isStreaming.value) return // Skip if already capturing or not streaming

  try {
    isCapturing.value = true
    const startTime = performance.now()
    
    // Create a copy of options to avoid race conditions during quality changes
    const currentOptions = { ...processingOptions.value }
    
    // Add shorter timeout to prevent hanging
    const timeoutPromise = new Promise((_, reject) => {
      setTimeout(() => reject(new Error('Frame capture timeout')), 1000) // Reduced to 1 second timeout
    })
    
    const capturePromise = invoke('capture_frame', { options: currentOptions })
    const frame = await Promise.race([capturePromise, timeoutPromise])
    
    const captureTime = performance.now() - startTime
    if (captureTime > 100) {  // Log slow frames (reduced threshold)
      console.log(`Frontend: Slow frame capture took ${captureTime.toFixed(1)}ms`)
    }
    
    cameraFrame.value = frame.data
    frameCount.value++
    return frame
  } catch (error) {
    console.error('Failed to capture frame:', error)
    // If timeout or error, continue with next frame - don't disable filters automatically
    // as quality changes shouldn't require filter disabling
  } finally {
    isCapturing.value = false
  }
}

async function captureLoop() {
  if (!isStreaming.value) return

  // Simple capture with consistent timing and error recovery
  try {
    await captureFrame()
  } catch (error) {
    console.error('Capture loop error:', error)
    // Continue anyway - don't let single frame errors stop the stream
  }

  // Adaptive timing based on active filters
  let delay = 67 // Base 15 FPS
  
  // Count active filters
  const activeFilters = [
    processingOptions.value.apply_edge_detection,
    processingOptions.value.apply_blur,
    processingOptions.value.apply_grayscale,
    processingOptions.value.apply_sepia,
    processingOptions.value.apply_invert,
    processingOptions.value.brightness !== 0,
    processingOptions.value.contrast !== 0
  ].filter(Boolean).length
  
  // Slower FPS with more filters
  if (activeFilters > 2) {
    delay = 100 // 10 FPS with many filters
  } else if (activeFilters > 0) {
    delay = 80  // 12.5 FPS with some filters
  }

  // Continue the loop with adaptive timing
  if (isStreaming.value) {
    setTimeout(captureLoop, delay)
  }
}

async function toggleEdgeDetection() {
  processingOptions.value.apply_edge_detection = !processingOptions.value
    .apply_edge_detection
}

function updateHeight() {
  // Maintain 4:3 aspect ratio
  const width = processingOptions.value.resize_width
  processingOptions.value.resize_height = Math.round((width * 3) / 4)
}

onMounted(async () => {
  // Get default processing options from backend to ensure consistency
  try {
    const options = await invoke('get_default_processing_options')
    
    // Update all processing options to match backend defaults
    processingOptions.value.apply_edge_detection = options.apply_edge_detection
    processingOptions.value.apply_blur = options.apply_blur
    processingOptions.value.apply_grayscale = options.apply_grayscale
    processingOptions.value.apply_sepia = options.apply_sepia
    processingOptions.value.apply_invert = options.apply_invert
    processingOptions.value.brightness = options.brightness
    processingOptions.value.contrast = options.contrast
    processingOptions.value.resize_width = options.resize_width || 1280  // Handle Option<u32>
    processingOptions.value.resize_height = options.resize_height || 720  // Handle Option<u32>
    processingOptions.value.jpeg_quality = options.jpeg_quality
    
    // Sync slider values with backend defaults
    qualitySliderValue.value = options.jpeg_quality
    brightnessSliderValue.value = options.brightness || 0
    contrastSliderValue.value = options.contrast || 0
    
    console.log('Frontend: Initialized with backend defaults:', {
      size: `${processingOptions.value.resize_width}x${processingOptions.value.resize_height}`,
      quality: processingOptions.value.jpeg_quality,
      brightness: processingOptions.value.brightness,
      contrast: processingOptions.value.contrast
    })
  } catch (error) {
    console.error('Failed to get default options, using frontend defaults:', error)
  }
})
</script>
