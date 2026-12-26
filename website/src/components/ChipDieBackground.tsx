import { useEffect, useRef } from 'react'
import { OBSIDIAN_GOLD } from '../context/AppContext'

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
 * Sharpened & Expanded VERDAMT Obsidian & Antique-Gold Silicon Processor Hero Canvas.
 * Pre-renders the static etched wafer grid, fiducial crosshairs, concentric clock rings,
 * carved bus traces, and micro-vias onto an offscreen canvas cache on resize so each
 * animation frame only blits the cached die + lightweight bezel rotation and gold pulses.
 */
export function ChipDieBackground() {
  const canvasRef = useRef<HTMLCanvasElement | null>(null)
  const containerRef = useRef<HTMLDivElement | null>(null)

  useEffect(() => {
    const canvas = canvasRef.current
    const container = containerRef.current
    if (!canvas || !container) return
    const ctx = canvas.getContext('2d')
    if (!ctx) return

    const reducedMotion = window.matchMedia('(prefers-reduced-motion: reduce)').matches
    const staticCanvas = document.createElement('canvas')
    const sCtx = staticCanvas.getContext('2d')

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
      const cx = isDesktop ? w * 0.725 : w * 0.5
      const cy = isDesktop ? h * 0.48 : h * 0.57
      const dieHalfW = isDesktop ? 196 : Math.min(w * 0.34, 136)
      const dieHalfH = isDesktop ? 196 : 126

      const westLanes = isDesktop ? 10 : 5
      for (let i = 0; i < westLanes; i++) {
        const t = (i / (westLanes - 1)) * 2 - 1
        const startY = cy + t * (dieHalfH * 0.86)
        const stepX = 58 + (i % 4) * 42
        const spreadY = startY + t * (isDesktop ? 168 : 66)
        const diagLen = Math.abs(spreadY - startY) * 0.92
        const farX = Math.max(18, w * 0.02 + (i % 3) * 34)
        const pts: Point[] = [
          { x: cx - dieHalfW, y: startY },
          { x: cx - dieHalfW - stepX, y: startY },
          { x: cx - dieHalfW - stepX - diagLen, y: spreadY },
          { x: farX + 36, y: spreadY },
          { x: farX, y: spreadY + (t >= 0 ? 36 : -36) },
        ]
        const primary = i % 2 === 0
        routes.push(makeRoute(pts, primary ? 1.35 : 0.95, primary ? 0.22 : 0.13))
      }

      const eastLanes = isDesktop ? 7 : 5
      for (let i = 0; i < eastLanes; i++) {
        const t = (i / (eastLanes - 1)) * 2 - 1
        const startY = cy + t * (dieHalfH * 0.82)
        const bend = 34 + (i % 3) * 24
        const endY = startY + t * 92
        routes.push(
          makeRoute(
            [
              { x: cx + dieHalfW, y: startY },
              { x: cx + dieHalfW + bend, y: startY },
              { x: cx + dieHalfW + bend + Math.abs(endY - startY), y: endY },
              { x: w - 10, y: endY },
            ],
            i % 2 === 0 ? 1.25 : 0.95,
            i % 2 === 0 ? 0.2 : 0.13,
          ),
        )
      }

      const vLanes = isDesktop ? 7 : 4
      for (let i = 0; i < vLanes; i++) {
        const off = (i - (vLanes - 1) / 2) * 38
        const sx = cx + off
        const bendX = sx + (off < 0 ? -52 - Math.abs(off) * 0.35 : 52 + Math.abs(off) * 0.35)
        const isPrimary = i === 1 || i === 3 || i === 5
        routes.push(
          makeRoute(
            [
              { x: sx, y: cy - dieHalfH },
              { x: sx, y: Math.max(28, cy - dieHalfH - 40) },
              { x: bendX, y: 0 },
            ],
            isPrimary ? 1.25 : 0.95,
            isPrimary ? 0.2 : 0.12,
          ),
        )
        routes.push(
          makeRoute(
            [
              { x: sx, y: cy + dieHalfH },
              { x: sx, y: Math.min(h - 28, cy + dieHalfH + 44) },
              { x: bendX, y: h },
            ],
            isPrimary ? 1.25 : 0.95,
            isPrimary ? 0.2 : 0.12,
          ),
        )
      }

      if (isDesktop) {
        for (let i = 0; i < 3; i++) {
          const xL = 26 + i * 18
          const y1 = h * (0.18 + i * 0.08)
          const xIn = xL + 42
          routes.push(
            makeRoute(
              [
                { x: xL, y: 0 },
                { x: xL, y: y1 },
                { x: xIn, y: y1 + 42 },
                { x: xIn, y: h * 0.78 },
                { x: xL, y: h * 0.78 + 42 },
                { x: xL, y: h },
              ],
              i === 1 ? 1.2 : 0.9,
              i === 1 ? 0.17 : 0.11,
            ),
          )
        }
      }

      let seed = 0x5a455254
      const rand = () => {
        seed = (seed * 1664525 + 1013904223) >>> 0
        return seed / 0xffffffff
      }

      const pulseCount = Math.min(routes.length, isDesktop ? 28 : 11)
      for (let i = 0; i < pulseCount; i++) {
        pulses.push({
          routeIdx: Math.floor((i * routes.length) / pulseCount),
          progress: rand(),
          speed: 0.09 + rand() * 0.16,
          tailFrac: 0.08 + rand() * 0.12,
          reverse: i % 3 === 0,
          intensity: 0.68 + rand() * 0.32,
        })
      }
    }

    const renderStaticLayer = () => {
      if (!sCtx) return
      const { rgb } = OBSIDIAN_GOLD
      sCtx.setTransform(dpr, 0, 0, dpr, 0, 0)
      sCtx.clearRect(0, 0, width, height)

      // 1. Etched Silicon Wafer Micro-Grid (baked once)
      const pitch = 48
      sCtx.strokeStyle = `rgba(${rgb}, 0.048)`
      sCtx.lineWidth = 1
      sCtx.beginPath()
      for (let x = 0; x <= width; x += pitch) {
        sCtx.moveTo(x + 0.5, 0)
        sCtx.lineTo(x + 0.5, height)
      }
      for (let y = 0; y <= height; y += pitch) {
        sCtx.moveTo(0, y + 0.5)
        sCtx.lineTo(width, y + 0.5)
      }
      sCtx.stroke()

      sCtx.strokeStyle = `rgba(${rgb}, 0.14)`
      sCtx.beginPath()
      for (let x = pitch * 2; x < width; x += pitch * 4) {
        for (let y = pitch * 2; y < height; y += pitch * 4) {
          sCtx.moveTo(x - 4.5, y + 0.5)
          sCtx.lineTo(x + 4.5, y + 0.5)
          sCtx.moveTo(x + 0.5, y - 4.5)
          sCtx.lineTo(x + 0.5, y + 4.5)
        }
      }
      sCtx.stroke()

      // 2. Concentric Processor-Clock Calibration Rings (baked once)
      const isDesktop = width >= 1024
      const cx = isDesktop ? width * 0.725 : width * 0.5
      const cy = isDesktop ? height * 0.48 : height * 0.57
      const rOuter = isDesktop ? 365 : 220
      const rMid = isDesktop ? 295 : 178

      sCtx.save()
      sCtx.strokeStyle = `rgba(${rgb}, 0.12)`
      sCtx.lineWidth = 1
      sCtx.beginPath()
      sCtx.arc(cx, cy, rOuter, 0, Math.PI * 2)
      sCtx.stroke()

      sCtx.setLineDash([3, 8])
      sCtx.strokeStyle = `rgba(${rgb}, 0.16)`
      sCtx.beginPath()
      sCtx.arc(cx, cy, rMid, 0, Math.PI * 2)
      sCtx.stroke()
      sCtx.setLineDash([])
      sCtx.restore()

      // 3. Carved Obsidian Shadow + Antique-Gold Bus Traces & Micro-Vias (baked once)
      sCtx.lineCap = 'round'
      sCtx.lineJoin = 'round'
      for (const route of routes) {
        sCtx.strokeStyle = 'rgba(0, 0, 0, 0.75)'
        sCtx.lineWidth = route.width + 1.6
        sCtx.beginPath()
        sCtx.moveTo(route.points[0].x, route.points[0].y + 1)
        for (let i = 1; i < route.points.length; i++) {
          sCtx.lineTo(route.points[i].x, route.points[i].y + 1)
        }
        sCtx.stroke()

        sCtx.strokeStyle = `rgba(${rgb}, ${route.alpha})`
        sCtx.lineWidth = route.width
        sCtx.beginPath()
        sCtx.moveTo(route.points[0].x, route.points[0].y)
        for (let i = 1; i < route.points.length; i++) {
          sCtx.lineTo(route.points[i].x, route.points[i].y)
        }
        sCtx.stroke()

        for (const via of [route.startVia, route.endVia]) {
          if (via.x <= 6 || via.x >= width - 6 || via.y <= 6 || via.y >= height - 6) continue
          sCtx.fillStyle = '#050507'
          sCtx.strokeStyle = `rgba(${rgb}, ${Math.min(0.65, route.alpha * 2.5)})`
          sCtx.lineWidth = 1.15
          sCtx.beginPath()
          sCtx.arc(via.x, via.y, 2.8, 0, Math.PI * 2)
          sCtx.fill()
          sCtx.stroke()
        }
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
      height = Math.max(480, Math.floor(rect.height))
      dpr = width < 768 ? 1 : Math.min(window.devicePixelRatio || 1, 1.5)
      canvas.width = Math.floor(width * dpr)
      canvas.height = Math.floor(height * dpr)
      staticCanvas.width = canvas.width
      staticCanvas.height = canvas.height
      canvas.style.width = `${width}px`
      canvas.style.height = `${height}px`
      ctx.setTransform(dpr, 0, 0, dpr, 0, 0)
      buildGeometry(width, height)
      renderStaticLayer()
    }

    const drawFrame = (nowSec: number, dt: number) => {
      const { rgb, hex, brightHex } = OBSIDIAN_GOLD
      ctx.clearRect(0, 0, width, height)
      // 1. Instant cached wafer + bus traces blit
      ctx.drawImage(staticCanvas, 0, 0, width, height)

      // 2. Slowly rotating 48-tick clock bezel on outer silicon ring
      const isDesktop = width >= 1024
      const cx = isDesktop ? width * 0.725 : width * 0.5
      const cy = isDesktop ? height * 0.48 : height * 0.57
      const rOuter = isDesktop ? 365 : 220

      const rot = reducedMotion ? 0 : nowSec * 0.035
      ctx.strokeStyle = `rgba(${rgb}, 0.24)`
      ctx.lineWidth = 1
      ctx.beginPath()
      for (let i = 0; i < 48; i++) {
        const a = rot + (i * Math.PI * 2) / 48
        const major = i % 4 === 0
        const r0 = rOuter - (major ? 10 : 5)
        ctx.moveTo(cx + Math.cos(a) * r0, cy + Math.sin(a) * r0)
        ctx.lineTo(cx + Math.cos(a) * rOuter, cy + Math.sin(a) * rOuter)
      }
      ctx.stroke()

      // 3. Running Antique-Gold Clock & Data Pulses
      const mobileDim = isDesktop ? 1 : 0.48
      if (!reducedMotion) {
        ctx.lineCap = 'round'
        ctx.lineJoin = 'round'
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

          ctx.strokeStyle = `rgba(${rgb}, ${0.26 * pulse.intensity * mobileDim})`
          ctx.lineWidth = route.width + 2.6
          strokeSubPath(route, tailDist, headDist)

          ctx.strokeStyle = `rgba(236, 214, 160, ${0.84 * pulse.intensity * mobileDim})`
          ctx.lineWidth = route.width + 0.55
          strokeSubPath(route, tailDist + (headDist - tailDist) * 0.35, headDist)

          const pt = samplePoint(route, headDist)
          ctx.fillStyle = brightHex
          ctx.globalAlpha = 0.94 * pulse.intensity * mobileDim
          ctx.beginPath()
          ctx.arc(pt.x, pt.y, isDesktop ? 2.0 : 1.5, 0, Math.PI * 2)
          ctx.fill()

          ctx.fillStyle = hex
          ctx.globalAlpha = 0.28 * pulse.intensity * mobileDim
          ctx.beginPath()
          ctx.arc(pt.x, pt.y, isDesktop ? 5.6 : 4.0, 0, Math.PI * 2)
          ctx.fill()
          ctx.globalAlpha = 1
        }

        for (let i = viaFlashes.length - 1; i >= 0; i--) {
          const f = viaFlashes[i]
          f.life -= dt * 1.8
          if (f.life <= 0) {
            viaFlashes.splice(i, 1)
            continue
          }
          ctx.strokeStyle = `rgba(236, 214, 160, ${f.life * 0.65})`
          ctx.lineWidth = 1.15
          ctx.beginPath()
          ctx.arc(f.x, f.y, 3 + (1 - f.life) * 9.5, 0, Math.PI * 2)
          ctx.stroke()
        }
      }
    }

    let rafId = 0
    let lastTime = performance.now()
    let lastRender = 0
    let isVisible = true
    let initialized = false

    const tick = (now: number) => {
      if (document.hidden || !isVisible || reducedMotion) {
        rafId = 0
        return
      }
      const interval = width < 768 ? 50 : 33
      if (now - lastRender >= interval) {
        const dt = Math.min(0.08, (now - lastTime) / 1000)
        lastTime = now
        lastRender = now
        drawFrame(now / 1000, dt)
      }
      rafId = window.requestAnimationFrame(tick)
    }

    const startLoop = () => {
      if (initialized && !reducedMotion && isVisible && !document.hidden && !rafId) {
        lastTime = performance.now()
        rafId = window.requestAnimationFrame(tick)
      }
    }

    const stopLoop = () => {
      if (rafId) {
        window.cancelAnimationFrame(rafId)
        rafId = 0
      }
    }

    let startTimer = 0
    const initTimer = window.setTimeout(() => {
      resize()
      drawFrame(0, 0)
      initialized = true
      startTimer = window.setTimeout(startLoop, 360)
    }, 60)

    const ro = new ResizeObserver(() => {
      if (!initialized) return
      const rect = container.getBoundingClientRect()
      const nextW = Math.max(320, Math.floor(rect.width))
      const nextH = Math.max(480, Math.floor(rect.height))
      if (nextW === width && nextH === height) return
      resize()
      drawFrame(0, 0)
    })
    ro.observe(container)

    const io =
      typeof IntersectionObserver !== 'undefined'
        ? new IntersectionObserver(
            ([entry]) => {
              isVisible = Boolean(entry?.isIntersecting)
              if (isVisible) startLoop()
              else stopLoop()
            },
            { threshold: 0.02 },
          )
        : null
    io?.observe(container)

    const onVisChange = () => {
      if (document.hidden) stopLoop()
      else startLoop()
    }
    document.addEventListener('visibilitychange', onVisChange)

    return () => {
      window.clearTimeout(initTimer)
      window.clearTimeout(startTimer)
      ro.disconnect()
      io?.disconnect()
      document.removeEventListener('visibilitychange', onVisChange)
      stopLoop()
    }
  }, [])

  return (
    <div ref={containerRef} aria-hidden="true" className="pointer-events-none absolute inset-0 overflow-hidden select-none">
      {/* Pure Pitch-Black Obsidian Base with Focused Antique-Gold Die Aura behind the Plate */}
      <div
        className="absolute inset-0"
        style={{
          background: [
            'radial-gradient(ellipse 48% 58% at 72.5% 48%, rgba(200, 174, 116, 0.14) 0%, rgba(124, 102, 58, 0.05) 45%, transparent 78%)',
            'radial-gradient(ellipse 46% 42% at 24% 36%, rgba(200, 174, 116, 0.045) 0%, transparent 70%)',
            'linear-gradient(180deg, #050507 0%, #070709 55%, #040406 100%)',
          ].join(', '),
        }}
      />
      <canvas ref={canvasRef} className="absolute inset-0 h-full w-full" />
      {/* Subtle dark legibility cradle behind left editorial typography */}
      <div
        className="absolute inset-0"
        style={{
          background:
            'radial-gradient(ellipse 52% 72% at 24% 50%, rgba(5, 5, 7, 0.66) 0%, transparent 72%)',
        }}
      />
    </div>
  )
}
