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
  progress: number // 0..1
  speed: number
  tailFrac: number
  reverse: boolean
  intensity: number
}

interface RegisterCell {
  x: number
  y: number
  w: number
  h: number
  phase: number
  speed: number
}

interface ViaFlash {
  x: number
  y: number
  life: number // 1 -> 0
}

/**
 * Living Obsidian Silicon Processor Die Background.
 * Renders an etched CPU substrate with 45-degree chamfered copper/gold bus traces,
 * micro-vias, peripheral cache/register arrays, and smooth traveling clock/data
 * pulses synchronized to the active ZERTA theme. Throttled to ~30 FPS, DPR-capped,
 * pauses when tab hidden, and renders statically under prefers-reduced-motion.
 */
export function ChipDieBackground() {
  const { themeMeta } = useApp()
  const canvasRef = useRef<HTMLCanvasElement | null>(null)
  const themeRef = useRef(themeMeta)

  useEffect(() => {
    themeRef.current = themeMeta
  }, [themeMeta])

  useEffect(() => {
    const canvas = canvasRef.current
    if (!canvas) return
    const ctx = canvas.getContext('2d')
    if (!ctx) return

    const reducedMotion = window.matchMedia('(prefers-reduced-motion: reduce)').matches

    let width = 0
    let height = 0
    let dpr = 1
    let routes: TraceRoute[] = []
    let pulses: SignalPulse[] = []
    let registers: RegisterCell[] = []
    let viaFlashes: ViaFlash[] = []

    const makeRoute = (pts: Point[], widthPx: number, alpha: number): TraceRoute => {
      const segLengths: number[] = []
      let totalLength = 0
      for (let i = 0; i < pts.length - 1; i++) {
        const dx = pts[i + 1].x - pts[i].x
        const dy = pts[i + 1].y - pts[i].y
        const len = Math.hypot(dx, dy)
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

    const buildDieGeometry = (w: number, h: number) => {
      routes = []
      pulses = []
      registers = []
      viaFlashes = []

      const cx = w * 0.5
      const cy = Math.min(h * 0.44, 420)
      const dieHalfW = Math.min(w * 0.16, 170)
      const dieHalfH = Math.min(h * 0.15, 118)
      const isNarrow = w < 720

      // 1. Central Processor Core -> Left & Right Multi-Lane Bus Fan-Outs (45-deg chamfers)
      const sideLanes = isNarrow ? 5 : 8
      for (let i = 0; i < sideLanes; i++) {
        const t = (i / (sideLanes - 1)) * 2 - 1 // -1..1
        const startY = cy + t * (dieHalfH * 0.84)
        const bend = 26 + Math.abs(t) * 58
        const spreadY = startY + t * (isNarrow ? 65 : 155)
        const midXOffset = dieHalfW + 38 + (i % 3) * 28

        // Left bus lane
        const leftPts: Point[] = [
          { x: cx - dieHalfW, y: startY },
          { x: cx - midXOffset, y: startY },
          { x: cx - midXOffset - bend, y: spreadY },
          { x: Math.max(18, cx - midXOffset - bend - (w * 0.18 + (i % 2) * 54)), y: spreadY },
          { x: 14, y: spreadY + (t >= 0 ? 22 : -22) },
        ]
        routes.push(makeRoute(leftPts, i % 3 === 0 ? 1.35 : 1.0, i % 3 === 0 ? 0.17 : 0.11))

        // Right mirrored bus lane
        const rightPts: Point[] = leftPts.map((p) => ({ x: w - p.x, y: p.y }))
        routes.push(makeRoute(rightPts, i % 3 === 0 ? 1.35 : 1.0, i % 3 === 0 ? 0.17 : 0.11))
      }

      // 2. Vertical North & South Bus Trunks (Memory / I/O Channels running down the page)
      const verticalLanes = isNarrow ? 4 : 6
      for (let i = 0; i < verticalLanes; i++) {
        const offset = (i - (verticalLanes - 1) / 2) * (isNarrow ? 30 : 38)
        const sx = cx + offset
        const bendX = sx + (offset < 0 ? -42 - Math.abs(offset) * 0.45 : 42 + Math.abs(offset) * 0.45)

        // North channels toward top clock edge
        routes.push(
          makeRoute(
            [
              { x: sx, y: cy - dieHalfH },
              { x: sx, y: Math.max(46, cy - dieHalfH - 44) },
              { x: bendX, y: Math.max(16, cy - dieHalfH - 86) },
              { x: bendX, y: 0 },
            ],
            1.05,
            0.12,
          ),
        )

        // South channels routing down toward lower telemetry & peripheral blocks
        const southY1 = cy + dieHalfH + 54 + (i % 2) * 24
        const southY2 = southY1 + Math.abs(bendX - sx) * 0.9
        routes.push(
          makeRoute(
            [
              { x: sx, y: cy + dieHalfH },
              { x: sx, y: southY1 },
              { x: bendX, y: southY2 },
              { x: bendX, y: h },
            ],
            i === 2 || i === 3 ? 1.3 : 1.0,
            i === 2 || i === 3 ? 0.16 : 0.1,
          ),
        )
      }

      // 3. Peripheral Flank High-Speed Buses (keeps lower viewport alive while scrolling)
      const flankCount = isNarrow ? 2 : 4
      for (let i = 0; i < flankCount; i++) {
        const xL = 28 + i * 24
        const yBreak1 = h * (0.24 + i * 0.14)
        const yBreak2 = yBreak1 + 52
        const xIn = xL + 34 + (i % 2) * 18

        const leftSpine: Point[] = [
          { x: xL, y: 0 },
          { x: xL, y: yBreak1 },
          { x: xIn, y: yBreak2 },
          { x: xIn, y: h * 0.78 },
          { x: xL, y: h * 0.78 + (xIn - xL) },
          { x: xL, y: h },
        ]
        routes.push(makeRoute(leftSpine, 1.0, 0.11))

        const rightSpine: Point[] = leftSpine.map((p) => ({ x: w - p.x, y: p.y }))
        routes.push(makeRoute(rightSpine, 1.0, 0.11))
      }

      // 4. Deterministic traveling signal pulses along routes
      let seed = 0x5a455254
      const rand = () => {
        seed = (seed * 1664525 + 1013904223) >>> 0
        return seed / 0xffffffff
      }

      const pulseCount = Math.min(routes.length, isNarrow ? 16 : 30)
      for (let i = 0; i < pulseCount; i++) {
        const routeIdx = Math.floor((i * routes.length) / pulseCount)
        pulses.push({
          routeIdx,
          progress: rand(),
          speed: 0.09 + rand() * 0.16,
          tailFrac: 0.08 + rand() * 0.11,
          reverse: i % 3 === 0,
          intensity: 0.58 + rand() * 0.36,
        })
      }

      // 5. Peripheral Silicon Register Micro-Arrays (calm clock-cadence cells in margins)
      if (!isNarrow) {
        const bankPositions = [
          { bx: 36, by: h * 0.22 },
          { bx: w - 108, by: h * 0.22 },
          { bx: 36, by: h * 0.68 },
          { bx: w - 108, by: h * 0.68 },
        ]
        for (const bank of bankPositions) {
          for (let r = 0; r < 5; r++) {
            for (let c = 0; c < 4; c++) {
              registers.push({
                x: bank.bx + c * 15,
                y: bank.by + r * 9,
                w: 9,
                h: 4,
                phase: rand() * Math.PI * 2,
                speed: 0.45 + rand() * 1.1,
              })
            }
          }
        }
      }
    }

    const samplePointOnRoute = (route: TraceRoute, dist: number): Point => {
      const clamped = Math.max(0, Math.min(route.totalLength, dist))
      let acc = 0
      for (let i = 0; i < route.segLengths.length; i++) {
        const segLen = route.segLengths[i]
        if (acc + segLen >= clamped || i === route.segLengths.length - 1) {
          const localT = segLen > 0 ? (clamped - acc) / segLen : 0
          const a = route.points[i]
          const b = route.points[i + 1]
          return {
            x: a.x + (b.x - a.x) * localT,
            y: a.y + (b.y - a.y) * localT,
          }
        }
        acc += segLen
      }
      return route.points[0]
    }

    const strokeSubPath = (route: TraceRoute, startDist: number, endDist: number) => {
      const d0 = Math.max(0, Math.min(startDist, endDist))
      const d1 = Math.min(route.totalLength, Math.max(startDist, endDist))
      if (d1 - d0 < 1) return

      const pStart = samplePointOnRoute(route, d0)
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

      const pEnd = samplePointOnRoute(route, d1)
      ctx.lineTo(pEnd.x, pEnd.y)
      ctx.stroke()
    }

    const resize = () => {
      width = window.innerWidth
      height = window.innerHeight
      dpr = Math.min(window.devicePixelRatio || 1, 1.5)
      canvas.width = Math.floor(width * dpr)
      canvas.height = Math.floor(height * dpr)
      canvas.style.width = `${width}px`
      canvas.style.height = `${height}px`
      ctx.setTransform(dpr, 0, 0, dpr, 0, 0)
      buildDieGeometry(width, height)
    }

    const drawFrame = (nowSec: number, dt: number) => {
      const { rgb, hex, brightHex } = themeRef.current
      ctx.clearRect(0, 0, width, height)

      // 1. Etched Silicon Wafer Micro-Grid & Fiducial Reticles
      const pitch = 48
      ctx.strokeStyle = `rgba(${rgb}, 0.032)`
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

      // Major die fiducial crosshairs every 192px
      ctx.strokeStyle = `rgba(${rgb}, 0.09)`
      ctx.beginPath()
      for (let x = pitch * 2; x < width; x += pitch * 4) {
        for (let y = pitch * 2; y < height; y += pitch * 4) {
          ctx.moveTo(x - 4, y + 0.5)
          ctx.lineTo(x + 4, y + 0.5)
          ctx.moveTo(x + 0.5, y - 4)
          ctx.lineTo(x + 0.5, y + 4)
        }
      }
      ctx.stroke()

      // 2. Central Processor Socket Package Outline (Subtle Architectural Anchor)
      const cx = width * 0.5
      const cy = Math.min(height * 0.44, 420)
      const dieHalfW = Math.min(width * 0.16, 170)
      const dieHalfH = Math.min(height * 0.15, 118)
      const ch = 14

      ctx.save()
      ctx.strokeStyle = `rgba(${rgb}, 0.16)`
      ctx.lineWidth = 1.15
      ctx.beginPath()
      ctx.moveTo(cx - dieHalfW + ch, cy - dieHalfH)
      ctx.lineTo(cx + dieHalfW - ch, cy - dieHalfH)
      ctx.lineTo(cx + dieHalfW, cy - dieHalfH + ch)
      ctx.lineTo(cx + dieHalfW, cy + dieHalfH - ch)
      ctx.lineTo(cx + dieHalfW - ch, cy + dieHalfH)
      ctx.lineTo(cx - dieHalfW + ch, cy + dieHalfH)
      ctx.lineTo(cx - dieHalfW, cy + dieHalfH - ch)
      ctx.lineTo(cx - dieHalfW, cy - dieHalfH + ch)
      ctx.closePath()
      ctx.stroke()

      // Inner silicon core reticle
      ctx.strokeStyle = `rgba(${rgb}, 0.08)`
      ctx.strokeRect(cx - dieHalfW * 0.72, cy - dieHalfH * 0.68, dieHalfW * 1.44, dieHalfH * 1.36)

      // LGA edge pin ticks along core die perimeter
      ctx.strokeStyle = `rgba(${rgb}, 0.24)`
      ctx.beginPath()
      for (let px = -dieHalfW + 24; px <= dieHalfW - 24; px += 14) {
        ctx.moveTo(cx + px, cy - dieHalfH - 6)
        ctx.lineTo(cx + px, cy - dieHalfH)
        ctx.moveTo(cx + px, cy + dieHalfH)
        ctx.lineTo(cx + px, cy + dieHalfH + 6)
      }
      for (let py = -dieHalfH + 22; py <= dieHalfH - 22; py += 14) {
        ctx.moveTo(cx - dieHalfW - 6, cy + py)
        ctx.lineTo(cx - dieHalfW, cy + py)
        ctx.moveTo(cx + dieHalfW, cy + py)
        ctx.lineTo(cx + dieHalfW + 6, cy + py)
      }
      ctx.stroke()

      // Etched peripheral die silkscreen labels (desktop flanks only)
      if (width >= 1024) {
        ctx.font = '10px "Fira Mono", monospace'
        ctx.fillStyle = `rgba(${rgb}, 0.2)`
        ctx.fillText('DIE::ZERTA_0111', 36, height * 0.22 - 10)
        ctx.fillText('BUS::PTY_INPROC', width - 134, height * 0.22 - 10)
        ctx.fillText('MEM::0_UNSAFE', 36, height * 0.68 - 10)
        ctx.fillText('NET::0_PORTS', width - 118, height * 0.68 - 10)
      }
      ctx.restore()

      // 3. Static Etched Bus Traces & Micro-Vias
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

        // Micro-via pads at start and terminal
        for (const via of [route.startVia, route.endVia]) {
          if (via.x <= 4 || via.x >= width - 4 || via.y <= 4 || via.y >= height - 4) continue
          ctx.fillStyle = '#050609'
          ctx.strokeStyle = `rgba(${rgb}, ${route.alpha * 2.1})`
          ctx.lineWidth = 1
          ctx.beginPath()
          ctx.arc(via.x, via.y, 2.7, 0, Math.PI * 2)
          ctx.fill()
          ctx.stroke()
        }
      }

      // 4. Peripheral Silicon Register Cells (calm pulsing status registers)
      for (const reg of registers) {
        const wave = reducedMotion ? 0.45 : (Math.sin(nowSec * reg.speed + reg.phase) + 1) * 0.5
        const active = wave > 0.72
        ctx.fillStyle = active ? `rgba(${rgb}, 0.28)` : `rgba(${rgb}, 0.055)`
        ctx.fillRect(reg.x, reg.y, reg.w, reg.h)
      }

      // 5. Traveling Processor Clock & Data Signal Packets
      if (!reducedMotion) {
        for (const pulse of pulses) {
          const route = routes[pulse.routeIdx]
          if (!route) continue

          pulse.progress += pulse.speed * dt
          if (pulse.progress >= 1) {
            pulse.progress -= 1
            const hitVia = pulse.reverse ? route.startVia : route.endVia
            if (hitVia.x > 4 && hitVia.x < width - 4 && hitVia.y > 4 && hitVia.y < height - 4) {
              viaFlashes.push({ x: hitVia.x, y: hitVia.y, life: 1 })
            }
          }

          const headFrac = pulse.reverse ? 1 - pulse.progress : pulse.progress
          const tailFrac = pulse.reverse
            ? Math.min(1, headFrac + pulse.tailFrac)
            : Math.max(0, headFrac - pulse.tailFrac)

          const headDist = headFrac * route.totalLength
          const tailDist = tailFrac * route.totalLength

          // Soft outer trace wake
          ctx.strokeStyle = `rgba(${rgb}, ${0.22 * pulse.intensity})`
          ctx.lineWidth = route.width + 2.4
          strokeSubPath(route, tailDist, headDist)

          // Crisp core signal beam
          ctx.strokeStyle = `rgba(${rgb}, ${0.72 * pulse.intensity})`
          ctx.lineWidth = route.width + 0.5
          strokeSubPath(route, tailDist + (headDist - tailDist) * 0.35, headDist)

          // Razor-sharp leading clock electron
          const headPt = samplePointOnRoute(route, headDist)
          ctx.fillStyle = brightHex
          ctx.globalAlpha = 0.85 * pulse.intensity
          ctx.beginPath()
          ctx.arc(headPt.x, headPt.y, 1.9, 0, Math.PI * 2)
          ctx.fill()

          // Subtle localized glow ring around head
          ctx.fillStyle = hex
          ctx.globalAlpha = 0.22 * pulse.intensity
          ctx.beginPath()
          ctx.arc(headPt.x, headPt.y, 5.2, 0, Math.PI * 2)
          ctx.fill()
          ctx.globalAlpha = 1
        }

        // 6. Via / Pad Switching Ring Flashes
        for (let i = viaFlashes.length - 1; i >= 0; i--) {
          const f = viaFlashes[i]
          f.life -= dt * 1.9
          if (f.life <= 0) {
            viaFlashes.splice(i, 1)
            continue
          }
          const radius = 3 + (1 - f.life) * 9
          ctx.strokeStyle = `rgba(${rgb}, ${f.life * 0.55})`
          ctx.lineWidth = 1.1
          ctx.beginPath()
          ctx.arc(f.x, f.y, radius, 0, Math.PI * 2)
          ctx.stroke()
        }
      }
    }

    resize()
    window.addEventListener('resize', resize)

    let rafId = 0
    let lastTime = performance.now()
    let lastRender = 0
    const frameIntervalMs = 33 // ~30 FPS — smooth while icy cool on integrated GPUs

    const tick = (now: number) => {
      if (document.hidden) {
        lastTime = now
        rafId = window.requestAnimationFrame(tick)
        return
      }
      if (now - lastRender >= frameIntervalMs) {
        const dt = Math.min(0.08, (now - lastTime) / 1000)
        lastTime = now
        lastRender = now
        drawFrame(now / 1000, dt)
      }
      rafId = window.requestAnimationFrame(tick)
    }

    if (reducedMotion) {
      drawFrame(0, 0)
    } else {
      rafId = window.requestAnimationFrame(tick)
    }

    return () => {
      window.removeEventListener('resize', resize)
      window.cancelAnimationFrame(rafId)
    }
  }, [])

  return (
    <div aria-hidden="true" className="pointer-events-none fixed inset-0 z-0 overflow-hidden select-none">
      {/* Deep Obsidian Silicon Wafer Base */}
      <div
        className="absolute inset-0"
        style={{
          background:
            'radial-gradient(ellipse 80% 52% at 50% 16%, rgba(var(--accent-rgb), 0.075) 0%, rgba(10, 13, 20, 0.32) 48%, #050609 100%)',
        }}
      />

      {/* Live Running Processor Trace & Clock Signal Canvas */}
      <canvas ref={canvasRef} className="absolute inset-0 h-full w-full opacity-95" />

      {/* Center Column Soft Legibility Veil (preserves crisp edges while protecting body copy contrast) */}
      <div
        className="absolute inset-0"
        style={{
          background:
            'radial-gradient(ellipse 64% 68% at 50% 50%, rgba(5, 6, 9, 0.56) 0%, rgba(5, 6, 9, 0.22) 66%, rgba(5, 6, 9, 0.72) 100%)',
        }}
      />
    </div>
  )
}
