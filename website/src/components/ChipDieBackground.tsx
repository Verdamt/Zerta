import { useEffect, useRef } from 'react'
import { useApp } from '../context/AppContext'

interface Point {
  x: number
  y: number
}

interface TraceRoute {
  points: Point[]
  segLengths: number[]
  totalLength: number
  width: number
  alpha: number
  endVia: Point
  startVia: Point
}

interface SignalPulse {
  routeIdx: number
  progress: number
  speed: number
  tailFrac: number
  reverse: boolean
  intensity: number
}

interface ViaFlash {
  x: number
  y: number
  life: number
}

/**
 * Refined VERDAMT Obsidian Silicon Processor Die Hero Background.
 * Anchored around the right-hand Observatory Crest Frame on desktop (and centered
 * on mobile): etched blueprint wafer grid + 45-degree chamfered gold PCB bus traces
 * + calm traveling clock pulses. Clean, restrained, zero clutter.
 */
export function ChipDieBackground() {
  const { themeMeta } = useApp()
  const canvasRef = useRef<HTMLCanvasElement | null>(null)
  const containerRef = useRef<HTMLDivElement | null>(null)
  const themeRef = useRef(themeMeta)

  useEffect(() => {
    themeRef.current = themeMeta
  }, [themeMeta])

  useEffect(() => {
    const canvas = canvasRef.current
    const container = containerRef.current
    if (!canvas || !container) return
    const ctx = canvas.getContext('2d')
    if (!ctx) return

    const reducedMotion = window.matchMedia('(prefers-reduced-motion: reduce)').matches

    let width = 0
    let height = 0
    let dpr = 1
    let routes: TraceRoute[] = []
    let pulses: SignalPulse[] = []
    let viaFlashes: ViaFlash[] = []

    const makeRoute = (pts: Point[], widthPx: number, alpha: number): TraceRoute => {
      const segLengths: number[] = []
      let totalLength = 0
      for (let i = 0; i < pts.length - 1; i++) {
        const len = Math.hypot(pts[i + 1].x - pts[i].x, pts[i + 1].y - pts[i].y)
        segLengths.push(len)
        totalLength += len
      }
      return {
        points: pts,
        segLengths,
        totalLength: Math.max(1, totalLength),
        width: widthPx,
        alpha,
        startVia: pts[0],
        endVia: pts[pts.length - 1],
      }
    }

    const buildGeometry = (w: number, h: number) => {
      routes = []
      pulses = []
      viaFlashes = []

      const isDesktop = w >= 1024
      // Align silicon core hub behind the Observatory Crest Plate on the right (desktop) or center (mobile)
      const cx = isDesktop ? w * 0.72 : w * 0.5
      const cy = isDesktop ? h * 0.48 : h * 0.56
      const dieHalfW = isDesktop ? 175 : Math.min(w * 0.32, 130)
      const dieHalfH = isDesktop ? 175 : 120

      // Left-radiating data buses across the hero editorial space
      const westLanes = isDesktop ? 7 : 4
      for (let i = 0; i < westLanes; i++) {
        const t = (i / (westLanes - 1)) * 2 - 1
        const startY = cy + t * (dieHalfH * 0.78)
        const stepX = 76 + (i % 3) * 44
        const bendY = startY + t * (isDesktop ? 115 : 54)
        const pts: Point[] = [
          { x: cx - dieHalfW, y: startY },
          { x: cx - dieHalfW - stepX, y: startY },
          { x: cx - dieHalfW - stepX - Math.abs(bendY - startY) * 0.85, y: bendY },
          { x: Math.max(16, w * 0.04 + (i % 2) * 32), y: bendY },
        ]
        routes.push(makeRoute(pts, i % 3 === 0 ? 1.25 : 0.95, i % 3 === 0 ? 0.16 : 0.1))
      }

      // East-radiating buses to right viewport edge
      const eastLanes = isDesktop ? 5 : 4
      for (let i = 0; i < eastLanes; i++) {
        const t = (i / (eastLanes - 1)) * 2 - 1
        const startY = cy + t * (dieHalfH * 0.72)
        const bend = 40 + (i % 2) * 28
        const endY = startY + t * 72
        routes.push(
          makeRoute(
            [
              { x: cx + dieHalfW, y: startY },
              { x: cx + dieHalfW + bend, y: startY },
              { x: cx + dieHalfW + bend + Math.abs(endY - startY), y: endY },
              { x: w - 12, y: endY },
            ],
            1.0,
            0.12,
          ),
        )
      }

      // North & South vertical clock trunks
      const vLanes = isDesktop ? 5 : 3
      for (let i = 0; i < vLanes; i++) {
        const off = (i - (vLanes - 1) / 2) * 44
        const sx = cx + off
        const bendX = sx + (off < 0 ? -44 : 44)
        routes.push(
          makeRoute(
            [
              { x: sx, y: cy - dieHalfH },
              { x: sx, y: Math.max(24, cy - dieHalfH - 42) },
              { x: bendX, y: 0 },
            ],
            1.0,
            0.11,
          ),
        )
        routes.push(
          makeRoute(
            [
              { x: sx, y: cy + dieHalfH },
              { x: sx, y: Math.min(h - 24, cy + dieHalfH + 46) },
              { x: bendX, y: h },
            ],
            1.0,
            0.11,
          ),
        )
      }

      let seed = 0x5a455254
      const rand = () => {
        seed = (seed * 1664525 + 1013904223) >>> 0
        return seed / 0xffffffff
      }

      const pulseCount = Math.min(routes.length, isDesktop ? 22 : 12)
      for (let i = 0; i < pulseCount; i++) {
        pulses.push({
          routeIdx: Math.floor((i * routes.length) / pulseCount),
          progress: rand(),
          speed: 0.08 + rand() * 0.14,
          tailFrac: 0.09 + rand() * 0.1,
          reverse: i % 3 === 0,
          intensity: 0.55 + rand() * 0.35,
        })
      }
    }

    const samplePoint = (route: TraceRoute, dist: number): Point => {
      const clamped = Math.max(0, Math.min(route.totalLength, dist))
      let acc = 0
      for (let i = 0; i < route.segLengths.length; i++) {
        const segLen = route.segLengths[i]
        if (acc + segLen >= clamped || i === route.segLengths.length - 1) {
          const localT = segLen > 0 ? (clamped - acc) / segLen : 0
          const a = route.points[i]
          const b = route.points[i + 1]
          return { x: a.x + (b.x - a.x) * localT, y: a.y + (b.y - a.y) * localT }
        }
        acc += segLen
      }
      return route.points[0]
    }

    const strokeSubPath = (route: TraceRoute, startDist: number, endDist: number) => {
      const d0 = Math.max(0, Math.min(startDist, endDist))
      const d1 = Math.min(route.totalLength, Math.max(startDist, endDist))
      if (d1 - d0 < 1) return

      const pStart = samplePoint(route, d0)
      ctx.beginPath()
      ctx.moveTo(pStart.x, pStart.y)
      let acc = 0
      for (let i = 0; i < route.segLengths.length; i++) {
        const nextAcc = acc + route.segLengths[i]
        if (nextAcc > d0 && nextAcc < d1) {
          ctx.lineTo(route.points[i + 1].x, route.points[i + 1].y)
        }
        acc = nextAcc
      }
      const pEnd = samplePoint(route, d1)
      ctx.lineTo(pEnd.x, pEnd.y)
      ctx.stroke()
    }

    const resize = () => {
      const rect = container.getBoundingClientRect()
      width = Math.max(320, Math.floor(rect.width))
      height = Math.max(460, Math.floor(rect.height))
      dpr = Math.min(window.devicePixelRatio || 1, 1.5)
      canvas.width = Math.floor(width * dpr)
      canvas.height = Math.floor(height * dpr)
      canvas.style.width = `${width}px`
      canvas.style.height = `${height}px`
      ctx.setTransform(dpr, 0, 0, dpr, 0, 0)
      buildGeometry(width, height)
    }

    const drawFrame = (dt: number) => {
      const { rgb, hex, brightHex } = themeRef.current
      ctx.clearRect(0, 0, width, height)

      // Subtle architectural blueprint grid (matching verdamt.github.io 68px pitch)
      const pitch = 68
      ctx.strokeStyle = `rgba(${rgb}, 0.048)`
      ctx.lineWidth = 1
      ctx.beginPath()
      for (let x = 0; x <= width; x += pitch) {
        ctx.moveTo(x + 0.5, 0)
        ctx.lineTo(x + 0.5, height)
      }
      for (let y = 0; y <= height; y += pitch) {
        ctx.moveTo(0, y + 0.5)
        ctx.lineTo(width, y + 0.5)
      }
      ctx.stroke()

      // Etched bus traces & micro-vias
      ctx.lineCap = 'round'
      ctx.lineJoin = 'round'
      for (const route of routes) {
        ctx.strokeStyle = `rgba(${rgb}, ${route.alpha})`
        ctx.lineWidth = route.width
        ctx.beginPath()
        ctx.moveTo(route.points[0].x, route.points[0].y)
        for (let i = 1; i < route.points.length; i++) {
          ctx.lineTo(route.points[i].x, route.points[i].y)
        }
        ctx.stroke()

        for (const via of [route.startVia, route.endVia]) {
          if (via.x <= 6 || via.x >= width - 6 || via.y <= 6 || via.y >= height - 6) continue
          ctx.fillStyle = '#07080b'
          ctx.strokeStyle = `rgba(${rgb}, ${route.alpha * 2.2})`
          ctx.lineWidth = 1
          ctx.beginPath()
          ctx.arc(via.x, via.y, 2.5, 0, Math.PI * 2)
          ctx.fill()
          ctx.stroke()
        }
      }

      if (!reducedMotion) {
        for (const pulse of pulses) {
          const route = routes[pulse.routeIdx]
          if (!route) continue

          pulse.progress += pulse.speed * dt
          if (pulse.progress >= 1) {
            pulse.progress -= 1
            const hit = pulse.reverse ? route.startVia : route.endVia
            if (hit.x > 6 && hit.x < width - 6 && hit.y > 6 && hit.y < height - 6) {
              viaFlashes.push({ x: hit.x, y: hit.y, life: 1 })
            }
          }

          const headFrac = pulse.reverse ? 1 - pulse.progress : pulse.progress
          const tailFrac = pulse.reverse
            ? Math.min(1, headFrac + pulse.tailFrac)
            : Math.max(0, headFrac - pulse.tailFrac)

          const headDist = headFrac * route.totalLength
          const tailDist = tailFrac * route.totalLength

          ctx.strokeStyle = `rgba(${rgb}, ${0.2 * pulse.intensity})`
          ctx.lineWidth = route.width + 2.2
          strokeSubPath(route, tailDist, headDist)

          ctx.strokeStyle = `rgba(${rgb}, ${0.68 * pulse.intensity})`
          ctx.lineWidth = route.width + 0.4
          strokeSubPath(route, tailDist + (headDist - tailDist) * 0.35, headDist)

          const pt = samplePoint(route, headDist)
          ctx.fillStyle = brightHex
          ctx.globalAlpha = 0.85 * pulse.intensity
          ctx.beginPath()
          ctx.arc(pt.x, pt.y, 1.8, 0, Math.PI * 2)
          ctx.fill()

          ctx.fillStyle = hex
          ctx.globalAlpha = 0.2 * pulse.intensity
          ctx.beginPath()
          ctx.arc(pt.x, pt.y, 4.8, 0, Math.PI * 2)
          ctx.fill()
          ctx.globalAlpha = 1
        }

        for (let i = viaFlashes.length - 1; i >= 0; i--) {
          const f = viaFlashes[i]
          f.life -= dt * 1.9
          if (f.life <= 0) {
            viaFlashes.splice(i, 1)
            continue
          }
          ctx.strokeStyle = `rgba(${rgb}, ${f.life * 0.5})`
          ctx.lineWidth = 1
          ctx.beginPath()
          ctx.arc(f.x, f.y, 3 + (1 - f.life) * 8, 0, Math.PI * 2)
          ctx.stroke()
        }
      }
    }

    resize()
    const ro = new ResizeObserver(resize)
    ro.observe(container)

    let rafId = 0
    let lastTime = performance.now()
    let lastRender = 0

    const tick = (now: number) => {
      if (document.hidden) {
        lastTime = now
        rafId = window.requestAnimationFrame(tick)
        return
      }
      if (now - lastRender >= 33) {
        const dt = Math.min(0.08, (now - lastTime) / 1000)
        lastTime = now
        lastRender = now
        drawFrame(dt)
      }
      rafId = window.requestAnimationFrame(tick)
    }

    if (reducedMotion) {
      drawFrame(0)
    } else {
      rafId = window.requestAnimationFrame(tick)
    }

    return () => {
      ro.disconnect()
      window.cancelAnimationFrame(rafId)
    }
  }, [])

  return (
    <div ref={containerRef} aria-hidden="true" className="pointer-events-none absolute inset-0 overflow-hidden select-none">
      <div
        className="absolute inset-0"
        style={{
          background:
            'radial-gradient(ellipse 68% 60% at 72% 48%, rgba(var(--accent-rgb), 0.085) 0%, rgba(11, 14, 22, 0.24) 48%, #07080b 100%)',
        }}
      />
      <canvas ref={canvasRef} className="absolute inset-0 h-full w-full" />
      <div
        className="absolute inset-0"
        style={{
          background:
            'radial-gradient(ellipse 56% 74% at 28% 50%, rgba(7, 8, 11, 0.62) 0%, transparent 72%)',
        }}
      />
    </div>
  )
}
