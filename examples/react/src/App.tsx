import { useState, useEffect } from 'react'
import { WidgetMap } from './components/WidgetMap'

export default function App() {
  const [wasmReady, setWasmReady] = useState(false)
  const [error, setError] = useState<string | null>(null)

  useEffect(() => {
    async function loadWasm() {
      try {
        const wasm = await import('./wasm/widget_map_core.js')
        await wasm.default()
        wasm.initWidgetMap()
        console.log('Widget Map version:', wasm.version())
        setWasmReady(true)
      } catch (err) {
        console.error('Failed to load WASM:', err)
        setError('Failed to load WASM module. Run: npm run wasm')
      }
    }
    loadWasm()
  }, [])

  if (error) {
    return (
      <div className="loading">
        <p>{error}</p>
      </div>
    )
  }

  if (!wasmReady) {
    return <div className="loading">Loading WASM...</div>
  }

  return <WidgetMap />
}
