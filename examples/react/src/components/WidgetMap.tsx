import { useRef, useEffect, useState, useCallback } from 'react'

const TILE_SIZE = 256
const TILE_SERVER = 'http://localhost:8080/tiles'

interface MapState {
  center: { lat: number; lng: number }
  zoom: number
  tileCount: number
  markerCount: number
}

export function WidgetMap() {
  const canvasRef = useRef<HTMLCanvasElement>(null)
  const mapRef = useRef<any>(null)
  const wasmRef = useRef<any>(null)
  const tileCacheRef = useRef<Map<string, HTMLImageElement>>(new Map())
  const markersRef = useRef<Map<number, {lat: number, lng: number}>>(new Map())
  const isDraggingRef = useRef(false)
  const animationRef = useRef<number | null>(null)

  const [mapState, setMapState] = useState<MapState>({
    center: { lat: 55.7558, lng: 37.6173 },
    zoom: 10,
    tileCount: 0,
    markerCount: 0
  })

  const updateMapState = useCallback(() => {
    if (!mapRef.current) return
    const map = mapRef.current
    const center = map.getCenter()
    setMapState({
      center: { lat: center.lat, lng: center.lng },
      zoom: map.getZoom(),
      tileCount: map.getVisibleTiles().length,
      markerCount: map.markerCount()
    })
  }, [])

  const render = useCallback(() => {
    const canvas = canvasRef.current
    const map = mapRef.current
    if (!canvas || !map) return

    const ctx = canvas.getContext('2d')
    if (!ctx) return

    ctx.clearRect(0, 0, canvas.width, canvas.height)
    ctx.fillStyle = '#b5d0d0'
    ctx.fillRect(0, 0, canvas.width, canvas.height)

    const tiles = map.getVisibleTiles()
    const zoom = map.getZoom()
    const center = map.getCenter()

    tiles.forEach((tile: any) => {
      renderTile(ctx, canvas, tile.x, tile.y, tile.z, zoom, center)
    })

    if (wasmRef.current) {
      renderMarkers(ctx, canvas, map, wasmRef.current)
    }

    map.didRender(performance.now())
  }, [])

  const renderTile = useCallback((
    ctx: CanvasRenderingContext2D,
    canvas: HTMLCanvasElement,
    tileX: number,
    tileY: number,
    tileZ: number,
    zoom: number,
    center: { lat: number; lng: number }
  ) => {
    const key = `${tileZ}/${tileX}/${tileY}`
    const cache = tileCacheRef.current

    let img = cache.get(key)
    if (!img) {
      img = new Image()
      img.crossOrigin = 'anonymous'
      img.onload = () => render()
      img.src = `${TILE_SERVER}/${tileZ}/${tileX}/${tileY}.png`
      cache.set(key, img)
    }

    if (!img.complete) return

    const scale = Math.pow(2, zoom - tileZ)
    const size = TILE_SIZE * scale
    const worldSize = TILE_SIZE * Math.pow(2, zoom)

    const centerPixelX = ((center.lng + 180) / 360) * worldSize
    const latRad = center.lat * Math.PI / 180
    const centerPixelY = (1 - Math.log(Math.tan(latRad) + 1 / Math.cos(latRad)) / Math.PI) / 2 * worldSize

    const tilePixelX = tileX * TILE_SIZE * scale
    const tilePixelY = tileY * TILE_SIZE * scale

    const screenX = canvas.width / 2 + (tilePixelX - centerPixelX)
    const screenY = canvas.height / 2 + (tilePixelY - centerPixelY)

    ctx.drawImage(img, screenX, screenY, size, size)
  }, [render])

  const renderMarkers = useCallback((
    ctx: CanvasRenderingContext2D,
    canvas: HTMLCanvasElement,
    map: any,
    wasm: any
  ) => {
    const markerCount = map.markerCount()
    if (markerCount === 0) return

    const bounds = map.getBounds()
    const markers = markersRef.current

    markers.forEach((pos, id) => {
      if (pos.lat < bounds.sw.lat || pos.lat > bounds.ne.lat ||
          pos.lng < bounds.sw.lng || pos.lng > bounds.ne.lng) {
        return
      }

      const screenPos = map.latLngToScreen(pos.lat, pos.lng)

      ctx.beginPath()
      ctx.arc(screenPos.x, screenPos.y, 12, 0, Math.PI * 2)
      ctx.fillStyle = '#e74c3c'
      ctx.fill()
      ctx.strokeStyle = '#c0392b'
      ctx.lineWidth = 2
      ctx.stroke()

      ctx.beginPath()
      ctx.arc(screenPos.x, screenPos.y, 5, 0, Math.PI * 2)
      ctx.fillStyle = 'white'
      ctx.fill()
    })
  }, [])

  const animate = useCallback(() => {
    const map = mapRef.current
    if (!map) return

    const needsUpdate = map.update(performance.now())
    render()
    updateMapState()

    if (needsUpdate || map.needsRender()) {
      animationRef.current = requestAnimationFrame(animate)
    } else {
      animationRef.current = null
    }
  }, [render, updateMapState])

  const startAnimation = useCallback(() => {
    if (animationRef.current === null) {
      animate()
    }
  }, [animate])

  useEffect(() => {
    const canvas = canvasRef.current
    if (!canvas) return

    const resizeCanvas = () => {
      canvas.width = window.innerWidth
      canvas.height = window.innerHeight
      if (mapRef.current) {
        mapRef.current.resize(canvas.width, canvas.height)
        render()
      }
    }

    resizeCanvas()

    import('../wasm/widget_map_core.js').then((wasm) => {
      wasmRef.current = wasm
      const config = new wasm.MapConfig()
      config.center = new wasm.LatLng(55.7558, 37.6173)
      config.zoom = 10
      config.minZoom = 0
      config.maxZoom = 18

      mapRef.current = new wasm.MapController(config, canvas.width, canvas.height)
      render()
      updateMapState()
    })

    window.addEventListener('resize', resizeCanvas)
    return () => {
      window.removeEventListener('resize', resizeCanvas)
      if (animationRef.current) {
        cancelAnimationFrame(animationRef.current)
      }
    }
  }, [render, updateMapState])

  const handleMouseDown = useCallback((e: React.MouseEvent) => {
    isDraggingRef.current = true
    mapRef.current?.onPointerDown(e.clientX, e.clientY, performance.now())
  }, [])

  const handleMouseMove = useCallback((e: React.MouseEvent) => {
    if (isDraggingRef.current && mapRef.current) {
      mapRef.current.onPointerMove(e.clientX, e.clientY, performance.now())
      render()
      updateMapState()
    }
  }, [render, updateMapState])

  const handleMouseUp = useCallback(() => {
    if (isDraggingRef.current) {
      isDraggingRef.current = false
      mapRef.current?.onPointerUp(performance.now())
      render()
    }
  }, [render])

  const handleWheel = useCallback((e: React.WheelEvent) => {
    e.preventDefault()
    mapRef.current?.onWheel(e.deltaY, e.clientX, e.clientY, performance.now())
    render()
    updateMapState()
  }, [render, updateMapState])

  const handleDblClick = useCallback((e: React.MouseEvent) => {
    mapRef.current?.onDblClick(e.clientX, e.clientY, performance.now())
    startAnimation()
  }, [startAnimation])

  const handleZoomIn = useCallback(() => {
    mapRef.current?.zoomIn()
    render()
    updateMapState()
  }, [render, updateMapState])

  const handleZoomOut = useCallback(() => {
    mapRef.current?.zoomOut()
    render()
    updateMapState()
  }, [render, updateMapState])

  const handleAddMarker = useCallback(() => {
    if (!mapRef.current || !wasmRef.current) return
    const wasm = wasmRef.current
    const center = mapRef.current.getCenter()
    const lat = center.lat + (Math.random() - 0.5) * 0.1
    const lng = center.lng + (Math.random() - 0.5) * 0.1
    const id = mapRef.current.addMarker(new wasm.LatLng(lat, lng))
    markersRef.current.set(id, { lat, lng })
    render()
    updateMapState()
  }, [render, updateMapState])

  return (
    <div className="map-container">
      <canvas
        ref={canvasRef}
        className="map-canvas"
        onMouseDown={handleMouseDown}
        onMouseMove={handleMouseMove}
        onMouseUp={handleMouseUp}
        onMouseLeave={handleMouseUp}
        onWheel={handleWheel}
        onDoubleClick={handleDblClick}
      />

      <div className="map-info">
        <div>Center: <span>{mapState.center.lat.toFixed(4)}, {mapState.center.lng.toFixed(4)}</span></div>
        <div>Zoom: <span>{mapState.zoom.toFixed(2)}</span></div>
        <div>Tiles: <span>{mapState.tileCount}</span></div>
        <div>Markers: <span>{mapState.markerCount}</span></div>
      </div>

      <div className="map-controls">
        <button onClick={handleZoomIn}>+</button>
        <button onClick={handleZoomOut}>−</button>
      </div>

      <button className="marker-button" onClick={handleAddMarker}>
        Add Marker
      </button>
    </div>
  )
}
