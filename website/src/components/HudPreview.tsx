import { useEffect, useMemo, useRef, useState } from 'react'
import {
  Command,
  Maximize2,
  Minimize2,
  PanelRightClose,
  PanelRightOpen,
  Search,
  ShieldCheck,
  Terminal,
  X,
} from 'lucide-react'
import { OBSIDIAN_GOLD, useApp } from '../context/AppContext'
import { WORKSPACE_VERSION } from '../data/releases'

type RailTab = 'SYS' | 'GLOBE' | 'FILES' | 'RADAR'

interface TermEntry {
  cmd: string
  outputs: { text: string; tone?: 'ok' | 'accent' | 'muted' }[]
}

const DEMO_COMMANDS_ACT1: {
  startMs: number
  charMs: number
  execDelayMs: number
  cmd: string
  outputs: { text: string; tone?: 'ok' | 'accent' | 'muted' }[]
}[] = [
  {
    startMs: 2000,
    charMs: 32,
    execDelayMs: 180,
    cmd: 'ss -tulnp | grep zerta',
    outputs: [
      { text: '0 listening TCP/UDP ports (in-process)', tone: 'ok' },
    ],
  },
  {
    startMs: 3450,
    charMs: 32,
    execDelayMs: 180,
    cmd: 'hostname && uname -sr',
    outputs: [
      { text: 'zerta-linux · Linux 6.x x86_64', tone: 'muted' },
    ],
  },
  {
    startMs: 4850,
    charMs: 34,
    execDelayMs: 180,
    cmd: 'zerta --version',
    outputs: [
      { text: `zerta ${WORKSPACE_VERSION} (9 crates · 0 unsafe)`, tone: 'accent' },
    ],
  },
  {
    startMs: 6150,
    charMs: 32,
    execDelayMs: 180,
    cmd: 'ls ~/.config/zerta',
    outputs: [
      { text: 'config.toml  shortcuts.toml  state.db', tone: 'muted' },
    ],
  },
  {
    startMs: 7500,
    charMs: 32,
    execDelayMs: 180,
    cmd: 'ps -o rss,comm -p $$',
    outputs: [
      { text: '142.8 MiB RSS · 0 kB Swap · zerta', tone: 'ok' },
    ],
  },
]

const CLEAR_START_MS = 9200
const CLEAR_CHAR_MS = 65
const CLEAR_EXEC_DELAY_MS = 240

const DEMO_COMMANDS_ACT2: {
  startMs: number
  charMs: number
  execDelayMs: number
  cmd: string
  outputs: { text: string; tone?: 'ok' | 'accent' | 'muted' }[]
}[] = [
  {
    startMs: 10500,
    charMs: 30,
    execDelayMs: 180,
    cmd: 'zerta --print-privacy-report',
    outputs: [
      { text: 'posture=offline-first · 0 listening ports', tone: 'ok' },
      { text: 'update_check=off · geoip=local .mmdb', tone: 'muted' },
    ],
  },
  {
    startMs: 12400,
    charMs: 32,
    execDelayMs: 180,
    cmd: 'zerta --check-config',
    outputs: [
      { text: 'layout=Command · theme=verdamt-obsidian', tone: 'accent' },
    ],
  },
  {
    startMs: 13950,
    charMs: 32,
    execDelayMs: 180,
    cmd: 'ls assets/themes',
    outputs: [
      { text: 'verdamt-obsidian  nord-slate  midnight-amber', tone: 'muted' },
      { text: 'stealth-mono      crimson-watch', tone: 'muted' },
    ],
  },
  {
    startMs: 15450,
    charMs: 30,
    execDelayMs: 200,
    cmd: 'cargo test --workspace --quiet',
    outputs: [
      { text: '149 passed · 0 failed (+12 audio)', tone: 'ok' },
    ],
  },
  {
    startMs: 17200,
    charMs: 32,
    execDelayMs: 200,
    cmd: 'cargo audit --quiet',
    outputs: [
      { text: '0 RustSec advisories · 9/9 crates 0-unsafe', tone: 'accent' },
    ],
  },
]

const CONFIG_FILES: { name: string; size: string; kind: string }[] = [
  { name: 'config.toml', size: '2.4K', kind: 'TOML' },
  { name: 'shortcuts.toml', size: '1.9K', kind: 'TOML' },
  { name: 'verdamt-obsidian.toml', size: '1.8K', kind: 'THEME' },
  { name: 'state.db', size: '36K', kind: 'SQLITE' },
  { name: 'privacy.policy', size: '0.6K', kind: 'LOCAL' },
]

function useClockString() {
  const [clock, setClock] = useState(() => new Date().toTimeString().slice(0, 8))
  useEffect(() => {
    const id = window.setInterval(() => {
      setClock(new Date().toTimeString().slice(0, 8))
    }, 1000)
    return () => window.clearInterval(id)
  }, [])
  return clock
}

function ObsidianGlobeCanvas({
  accentHex,
  brightHex,
  active,
}: {
  accentHex: string
  brightHex: string
  active: boolean
}) {
  const canvasRef = useRef<HTMLCanvasElement | null>(null)

  useEffect(() => {
    if (!active) return
    const canvas = canvasRef.current
    if (!canvas) return
    const ctx = canvas.getContext('2d')
    if (!ctx) return

    // Deterministic Fibonacci geodesic sphere echoing ZERTA's 3,937-tile Obsidian Globe
    const pts: { x: number; y: number; z: number; land: boolean }[] = []
    const count = 280
    const golden = Math.PI * (3 - Math.sqrt(5))
    for (let i = 0; i < count; i++) {
      const y = 1 - (i / (count - 1)) * 2
      const r = Math.sqrt(Math.max(0, 1 - y * y))
      const theta = golden * i
      const x = Math.cos(theta) * r
      const z = Math.sin(theta) * r
      // Deterministic continent-like density band for crisp visual silhouette
      const band = Math.sin(theta * 2.1 + y * 3.2) + Math.cos(y * 4.4 - theta * 1.3)
      pts.push({ x, y, z, land: band > -0.18 })
    }

    let raf = 0
    let angle = 0.4
    let lastDraw = 0
    let inView = false
    const reduced = window.matchMedia('(prefers-reduced-motion: reduce)').matches

    const renderGlobe = () => {
      const w = canvas.width
      const h = canvas.height
      const cx = w / 2
      const cy = h / 2
      const rad = Math.min(w, h) * 0.41

      ctx.clearRect(0, 0, w, h)

      // Outer rim & spherical graticule rings (v0.1.8 high-contrast globe styling)
      ctx.strokeStyle = accentHex
      ctx.globalAlpha = 0.22
      ctx.lineWidth = 1
      ctx.beginPath()
      ctx.arc(cx, cy, rad, 0, Math.PI * 2)
      ctx.stroke()

      ctx.globalAlpha = 0.12
      ctx.beginPath()
      ctx.ellipse(cx, cy, rad, rad * 0.34, 0, 0, Math.PI * 2)
      ctx.stroke()
      ctx.beginPath()
      ctx.ellipse(cx, cy, rad * 0.45, rad, 0, 0, Math.PI * 2)
      ctx.stroke()

      const cosA = Math.cos(angle)
      const sinA = Math.sin(angle)
      const tilt = 0.28
      const cosT = Math.cos(tilt)
      const sinT = Math.sin(tilt)

      for (const p of pts) {
        const rx = p.x * cosA - p.z * sinA
        const rz0 = p.x * sinA + p.z * cosA
        const ry = p.y * cosT - rz0 * sinT
        const rz = p.y * sinT + rz0 * cosT
        const depth = (rz + 1) * 0.5
        if (!p.land && depth < 0.5) continue

        ctx.fillStyle = depth > 0.72 && p.land ? brightHex : accentHex
        ctx.globalAlpha = p.land ? 0.16 + depth * 0.72 : 0.08 + depth * 0.14
        const sx = cx + rx * rad
        const sy = cy + ry * rad
        const size = p.land ? (depth > 0.62 ? 2.4 : 1.55) : 1.0
        ctx.fillRect(sx - size * 0.5, sy - size * 0.5, size, size)
      }

      // 2 Orbiting satellite telemetry pins
      for (const sat of [
        { speed: 1.9, tiltMul: 0.4, rMul: 1.13, phase: 0 },
        { speed: -1.35, tiltMul: -0.58, rMul: 1.09, phase: 2.1 },
      ]) {
        const a = angle * sat.speed + sat.phase
        const sx = cx + Math.cos(a) * rad * sat.rMul
        const sy = cy + Math.sin(a) * rad * sat.tiltMul
        ctx.globalAlpha = 0.92
        ctx.fillStyle = brightHex
        ctx.beginPath()
        ctx.arc(sx, sy, 2.2, 0, Math.PI * 2)
        ctx.fill()
      }
      ctx.globalAlpha = 1
    }

    const draw = (now: number) => {
      if (document.hidden || !inView || reduced) {
        raf = 0
        return
      }
      const interval = window.innerWidth < 768 ? 50 : 33
      if (now - lastDraw >= interval) {
        lastDraw = now
        renderGlobe()
        angle += 0.011
      }
      raf = window.requestAnimationFrame(draw)
    }

    const startLoop = () => {
      if (!reduced && inView && !document.hidden && !raf) {
        raf = window.requestAnimationFrame(draw)
      }
    }

    const stopLoop = () => {
      if (raf) {
        window.cancelAnimationFrame(raf)
        raf = 0
      }
    }

    renderGlobe()

    const io =
      typeof IntersectionObserver !== 'undefined'
        ? new IntersectionObserver(
            ([entry]) => {
              inView = Boolean(entry?.isIntersecting)
              if (inView) startLoop()
              else stopLoop()
            },
            { rootMargin: '60px 0px' },
          )
        : null
    if (io) {
      io.observe(canvas)
    } else {
      inView = true
      startLoop()
    }

    const onVisChange = () => {
      if (document.hidden) stopLoop()
      else startLoop()
    }
    document.addEventListener('visibilitychange', onVisChange)

    return () => {
      io?.disconnect()
      document.removeEventListener('visibilitychange', onVisChange)
      stopLoop()
    }
  }, [accentHex, brightHex, active])

  return <canvas ref={canvasRef} width={220} height={156} className="mx-auto block h-[130px] w-[184px]" />
}

export function HudPreview() {
  const { lang, scrollToSection } = useApp()
  const [railTab, setRailTab] = useState<RailTab>('GLOBE')
  const [railOpen, setRailOpen] = useState(true)
  const [zenMode, setZenMode] = useState(false)
  const [isFullscreenSim, setIsFullscreenSim] = useState(false)
  const [paletteOpen, setPaletteOpen] = useState(false)
  const [paletteQuery, setPaletteQuery] = useState('')
  const [fsListMode, setFsListMode] = useState(false)
  const [selectedFile, setSelectedFile] = useState('verdamt-obsidian.toml')
  const [notice, setNotice] = useState<string | null>(
    'Auto-GPU cache hit (<1ms DRM pre-probe) · 0 listening net ports',
  )
  const [showWelcome, setShowWelcome] = useState(true)
  const [termHistory, setTermHistory] = useState<TermEntry[]>([])
  const [typingCmd, setTypingCmd] = useState('')
  const termContainerRef = useRef<HTMLDivElement | null>(null)
  const termScrollRef = useRef<HTMLDivElement | null>(null)
  const demoStartedRef = useRef(false)
  const demoDoneRef = useRef(false)
  const demoTimersRef = useRef<number[]>([])
  const clock = useClockString()

  useEffect(() => {
    const scroller = termScrollRef.current
    if (scroller) {
      scroller.scrollTop = scroller.scrollHeight
    }
  }, [termHistory, typingCmd])

  useEffect(() => {
    const el = termContainerRef.current
    if (!el || demoStartedRef.current || demoDoneRef.current) return

    const schedule = (fn: () => void, ms: number) => {
      const id = window.setTimeout(fn, ms)
      demoTimersRef.current.push(id)
    }

    const startDemoOnce = () => {
      if (demoStartedRef.current || demoDoneRef.current) return
      demoStartedRef.current = true

      const scheduleSteps = (steps: typeof DEMO_COMMANDS_ACT1, markDoneOnLast = false) => {
        steps.forEach((step, idx) => {
          for (let i = 1; i <= step.cmd.length; i++) {
            const slice = step.cmd.slice(0, i)
            schedule(() => setTypingCmd(slice), step.startMs + i * step.charMs)
          }
          const execAt = step.startMs + step.cmd.length * step.charMs + step.execDelayMs
          schedule(() => {
            setTypingCmd('')
            setTermHistory((prev) => [...prev, { cmd: step.cmd, outputs: step.outputs }])
            if (markDoneOnLast && idx === steps.length - 1) {
              demoDoneRef.current = true
            }
          }, execAt)
        })
      }

      // Act 1: 2s idle -> 7s commands -> clear
      scheduleSteps(DEMO_COMMANDS_ACT1)

      const clearCmd = 'clear'
      for (let i = 1; i <= clearCmd.length; i++) {
        const slice = clearCmd.slice(0, i)
        schedule(() => setTypingCmd(slice), CLEAR_START_MS + i * CLEAR_CHAR_MS)
      }
      const clearExecAt = CLEAR_START_MS + clearCmd.length * CLEAR_CHAR_MS + CLEAR_EXEC_DELAY_MS
      schedule(() => {
        setTypingCmd('')
        setTermHistory([])
        setShowWelcome(false)
      }, clearExecAt)

      // Act 2: different commands after clear, stay on screen (no clear, no loop)
      scheduleSteps(DEMO_COMMANDS_ACT2, true)
    }

    const io =
      typeof IntersectionObserver !== 'undefined'
        ? new IntersectionObserver(
            ([entry]) => {
              if (entry?.isIntersecting) {
                startDemoOnce()
                io?.disconnect()
              }
            },
            { threshold: 0.2 },
          )
        : null

    if (io) {
      io.observe(el)
    } else {
      startDemoOnce()
    }

    return () => {
      io?.disconnect()
      for (const id of demoTimersRef.current) {
        window.clearTimeout(id)
      }
      demoTimersRef.current = []
      if (!demoDoneRef.current) {
        demoStartedRef.current = false
      }
    }
  }, [])

  const showRail = railOpen && !zenMode

  // Deterministic 220-cell (20x11) visual slice of ZERTA's 440-dot RAM matrix
  const ramDots = useMemo(() => {
    const arr: number[] = []
    let seed = 0x5a455254
    for (let i = 0; i < 220; i++) {
      seed = (seed * 1664525 + 1013904223) >>> 0
      const v = seed % 100
      arr.push(v < 34 ? 0.92 : v < 60 ? 0.34 : 0.09)
    }
    return arr
  }, [])

  const toggleZen = () => {
    setZenMode((prev) => {
      const next = !prev
      setNotice(
        next
          ? 'Layout -> Zen (100% terminal · 3D Globe GPU & PSS scans paused)'
          : 'Layout -> Zerta Command (Inspector Rail active)',
      )
      return next
    })
  }

  const toggleRail = () => {
    if (zenMode) {
      setZenMode(false)
      setRailOpen(true)
      setNotice('Exited Zen -> Inspector Rail expanded')
      return
    }
    setRailOpen((prev) => {
      const next = !prev
      setNotice(next ? `Inspector Rail opened (${railTab})` : 'Inspector Rail collapsed (terminal expanded)')
      return next
    })
  }

  const toggleFullscreenSim = () => {
    setIsFullscreenSim((prev) => {
      const next = !prev
      setNotice(
        next
          ? 'F11 -> Fullscreen mode active (press F11 or WIN anytime)'
          : 'F11 -> Resizable Windowed mode with native OS titlebar',
      )
      return next
    })
  }

  const paletteCommands = useMemo(() => {
    const base = [
      {
        id: 'zen',
        label: zenMode ? 'Layout: Switch to Zerta Command' : 'Layout: Switch to Zen Focus',
        hint: 'Ctrl+Shift+Z',
        run: toggleZen,
      },
      {
        id: 'rail',
        label: showRail ? 'Inspector Rail: Collapse' : 'Inspector Rail: Expand',
        hint: 'Ctrl+Shift+B',
        run: toggleRail,
      },
      {
        id: 'rail-sys',
        label: 'Inspector Tab: SYS (CPU / Memory / Top Processes)',
        hint: 'Rail',
        run: () => {
          setZenMode(false)
          setRailOpen(true)
          setRailTab('SYS')
        },
      },
      {
        id: 'rail-globe',
        label: 'Inspector Tab: GLOBE (3D WGSL + /proc TCP peers)',
        hint: 'Rail',
        run: () => {
          setZenMode(false)
          setRailOpen(true)
          setRailTab('GLOBE')
        },
      },
      {
        id: 'rail-files',
        label: 'Inspector Tab: FILES (CWD + Theme Switcher)',
        hint: 'Rail',
        run: () => {
          setZenMode(false)
          setRailOpen(true)
          setRailTab('FILES')
        },
      },
      {
        id: 'rail-radar',
        label: 'Inspector Tab: RADAR (Security Cockpit Posture)',
        hint: 'Rail',
        run: () => {
          setZenMode(false)
          setRailOpen(true)
          setRailTab('RADAR')
        },
      },
      {
        id: 'fs',
        label: 'Window: Toggle Fullscreen / Windowed',
        hint: 'F11',
        run: toggleFullscreenSim,
      },
      {
        id: 'download',
        label: `Jump to Download ZERTA v${WORKSPACE_VERSION}`,
        hint: '#download',
        run: () => scrollToSection('download'),
      },
    ]

    const q = paletteQuery.trim().toLowerCase()
    if (!q) return base
    return base.filter(
      (c) => c.label.toLowerCase().includes(q) || c.hint.toLowerCase().includes(q),
    )
  }, [zenMode, showRail, paletteQuery, scrollToSection])

  return (
    <div
      className="crest-frame relative overflow-hidden rounded-xl"
      style={{
        backgroundColor: '#060608',
      }}
    >
      <span aria-hidden="true" className="crest-corner crest-corner-tl z-10" />
      <span aria-hidden="true" className="crest-corner crest-corner-tr z-10" />
      <span aria-hidden="true" className="crest-corner crest-corner-bl z-10" />
      <span aria-hidden="true" className="crest-corner crest-corner-br z-10" />

      {/* Top Tactical Bar (Mirrors real ZERTA v0.1.11 Top Bar — clean 2-row on mobile, 1-row on desktop) */}
      <div
        className="flex flex-col gap-2 border-b px-3 py-2.5 text-[11px] lg:flex-row lg:items-center lg:justify-between lg:py-2"
        style={{ backgroundColor: '#0a0a0c', borderColor: 'var(--border)' }}
      >
        {/* Row 1 (Mobile): Emblem + Controls aligned | Desktop: Emblem + Tabs on left */}
        <div className="flex items-center justify-between gap-2 lg:justify-start">
          <div className="flex shrink-0 items-center gap-2">
            <img
              src="./assets/zerta-emblem-32.webp"
              alt="ZERTA"
              width={20}
              height={20}
              loading="lazy"
              decoding="async"
              className="h-5 w-5 rounded-[4px] object-contain"
            />
            <span
              className="font-display text-xs font-medium tracking-[0.14em]"
              style={{ color: 'var(--ink)' }}
            >
              ZERTA
            </span>
            <span className="font-mono text-[10px]" style={{ color: 'var(--muted)' }}>
              v{WORKSPACE_VERSION}
            </span>
          </div>

          {/* Mobile compact action controls on row 1 right */}
          <div className="flex items-center gap-1.5 font-mono text-[10px] lg:hidden">
            <button
              type="button"
              onClick={() => {
                setPaletteQuery('')
                setPaletteOpen((v) => !v)
              }}
              title="Open Command Palette (Ctrl+Shift+P)"
              className="inline-flex items-center gap-1 rounded border px-2 py-0.5 transition-colors cursor-pointer"
              style={{
                backgroundColor: paletteOpen ? 'var(--accent-soft)' : 'var(--code-bg)',
                borderColor: paletteOpen ? 'var(--accent)' : 'var(--border)',
                color: paletteOpen ? 'var(--accent-bright)' : 'var(--ink-2)',
              }}
            >
              <Command className="h-3 w-3" />
              <span>CMD</span>
            </button>
            <button
              type="button"
              onClick={toggleRail}
              title="Toggle Inspector Rail (Ctrl+Shift+B)"
              className="inline-flex items-center gap-1 rounded border px-2 py-0.5 transition-colors cursor-pointer"
              style={{
                backgroundColor: showRail ? 'var(--accent-soft)' : 'var(--code-bg)',
                borderColor: showRail ? 'var(--accent-ring)' : 'var(--border)',
                color: showRail ? 'var(--accent)' : 'var(--muted)',
              }}
            >
              {showRail ? <PanelRightClose className="h-3 w-3" /> : <PanelRightOpen className="h-3 w-3" />}
              <span>RAIL</span>
            </button>
            <button
              type="button"
              onClick={toggleZen}
              title="Toggle Zen Focus Mode (Ctrl+Shift+Z)"
              className="rounded border px-2 py-0.5 transition-colors cursor-pointer"
              style={{
                backgroundColor: zenMode ? 'var(--accent)' : 'var(--code-bg)',
                borderColor: zenMode ? 'var(--accent)' : 'var(--border)',
                color: zenMode ? '#050609' : 'var(--ink-2)',
                fontWeight: zenMode ? 700 : 400,
              }}
            >
              ZEN
            </button>
          </div>

          {/* Desktop workspace posture label */}
          <span
            className="ml-2 hidden rounded border px-2 py-0.5 font-mono text-[10px] tracking-[0.06em] lg:inline-flex"
            style={{
              backgroundColor: 'rgba(200, 174, 116, 0.06)',
              borderColor: 'var(--border)',
              color: 'var(--ink-2)',
            }}
          >
            Terminal · In-Process PTY
          </span>
        </div>

        {/* Desktop Right Controls: Clock, 0 Ports, Interactive Command/Rail/Zen/FS/Min */}
        <div className="hidden flex-wrap items-center gap-1.5 font-mono text-[10px] lg:flex">
          <span className="hidden items-center gap-1 rounded border px-2 py-0.5 xl:inline-flex" style={{ borderColor: 'rgba(111, 195, 154, 0.28)', backgroundColor: 'var(--ok-soft)', color: 'var(--ok)' }}>
            <ShieldCheck className="h-3 w-3" />
            <span>0 NET PORTS</span>
          </span>

          <span className="tabular hidden px-1.5 sm:inline" style={{ color: 'var(--accent)' }}>
            {clock}
          </span>

          <button
            type="button"
            onClick={() => {
              setPaletteQuery('')
              setPaletteOpen((v) => !v)
            }}
            title="Open Command Palette (Ctrl+Shift+P)"
            className="inline-flex items-center gap-1 rounded border px-2 py-0.5 transition-colors hover:bg-[var(--subtle)] cursor-pointer"
            style={{
              backgroundColor: paletteOpen ? 'var(--accent-soft)' : 'var(--code-bg)',
              borderColor: paletteOpen ? 'var(--accent)' : 'var(--border)',
              color: paletteOpen ? 'var(--accent-bright)' : 'var(--ink-2)',
            }}
          >
            <Command className="h-3 w-3" />
            <span>CMD</span>
          </button>

          <button
            type="button"
            onClick={toggleRail}
            title="Toggle Inspector Rail (Ctrl+Shift+B)"
            className="inline-flex items-center gap-1 rounded border px-2 py-0.5 transition-colors hover:bg-[var(--subtle)] cursor-pointer"
            style={{
              backgroundColor: showRail ? 'var(--accent-soft)' : 'var(--code-bg)',
              borderColor: showRail ? 'var(--accent-ring)' : 'var(--border)',
              color: showRail ? 'var(--accent)' : 'var(--muted)',
            }}
          >
            {showRail ? <PanelRightClose className="h-3 w-3" /> : <PanelRightOpen className="h-3 w-3" />}
            <span>RAIL</span>
          </button>

          <button
            type="button"
            onClick={toggleZen}
            title="Toggle Zen Focus Mode (Ctrl+Shift+Z)"
            className="rounded border px-2 py-0.5 transition-colors hover:bg-[var(--subtle)] cursor-pointer"
            style={{
              backgroundColor: zenMode ? 'var(--accent)' : 'var(--code-bg)',
              borderColor: zenMode ? 'var(--accent)' : 'var(--border)',
              color: zenMode ? '#050609' : 'var(--ink-2)',
              fontWeight: zenMode ? 700 : 400,
            }}
          >
            ZEN
          </button>

          <button
            type="button"
            onClick={toggleFullscreenSim}
            title="Toggle Fullscreen / Windowed (F11)"
            className="hidden items-center gap-1 rounded border px-1.5 py-0.5 transition-colors hover:bg-[var(--subtle)] sm:inline-flex cursor-pointer"
            style={{
              backgroundColor: 'var(--code-bg)',
              borderColor: 'var(--border)',
              color: 'var(--muted)',
            }}
          >
            {isFullscreenSim ? <Minimize2 className="h-3 w-3" /> : <Maximize2 className="h-3 w-3" />}
            <span>{isFullscreenSim ? 'FS' : 'WIN'}</span>
          </button>

          <button
            type="button"
            onClick={() =>
              setNotice('Minimize exits fullscreen cleanly first so Wayland/X11 compositors honor it.')
            }
            title="Minimize Window"
            aria-label="Minimize preview indicator"
            className="hidden rounded border px-1.5 py-0.5 transition-colors hover:bg-[var(--subtle)] sm:inline-block cursor-pointer"
            style={{
              backgroundColor: 'var(--code-bg)',
              borderColor: 'var(--border)',
              color: 'var(--muted)',
            }}
          >
            _
          </button>
        </div>
      </div>

      {/* Main Split Cockpit Workspace (74% Terminal + Collapsible Right Inspector Rail) */}
      <div className="hud-dot-bg relative p-3 sm:p-4">
        <div
          className={`grid min-w-0 gap-3 transition-all ${
            showRail ? 'lg:grid-cols-[minmax(0,1fr)_310px]' : 'grid-cols-1'
          }`}
        >
          {/* Terminal Card inside Left Cockpit Pane (fixed height prevents any vertical shift) */}
          <div
            ref={termContainerRef}
            className="hud-corner-frame flex h-[320px] min-w-0 flex-col justify-between overflow-hidden rounded-lg border p-3.5 sm:h-[360px] sm:p-4 lg:h-[380px]"
            style={{
              backgroundColor: 'rgba(7, 7, 9, 0.96)',
              borderColor: 'rgba(200, 174, 116, 0.28)',
            }}
          >
            <div className="flex min-h-0 flex-1 flex-col overflow-hidden">
              {/* Sub-header inside Terminal pane */}
              <div
                className="mb-3 flex shrink-0 flex-wrap items-center justify-between gap-2 border-b pb-2 font-mono text-[10px]"
                style={{ borderColor: 'rgba(var(--accent-rgb), 0.14)', color: 'var(--muted)' }}
              >
                <div className="flex items-center gap-2">
                  <Terminal className="h-3.5 w-3.5" style={{ color: 'var(--accent)' }} />
                  <span style={{ color: 'var(--ink-2)' }}>Terminal</span>
                </div>
                <span style={{ color: 'var(--accent)' }}>
                  {zenMode ? 'ZEN 100%' : showRail ? 'COMMAND ~74%' : 'EXPANDED 100%'}
                </span>
              </div>

              {/* Clean Live Terminal Output (locked box, auto-scrolls internally with zero layout push) */}
              <div
                ref={termScrollRef}
                className="no-scrollbar min-h-0 flex-1 space-y-2 overflow-y-auto font-mono text-[10.5px] leading-[1.55] sm:text-[12px] sm:leading-relaxed"
              >
                {showWelcome && (
                  <div style={{ color: 'var(--accent-bright)' }}>
                    Welcome to ZERTA v{WORKSPACE_VERSION} User
                  </div>
                )}

                {termHistory.map((entry, idx) => (
                  <div key={`${entry.cmd}-${idx}`} className="space-y-0.5">
                    <div className="flex flex-wrap items-baseline gap-1.5 break-all">
                      <span style={{ color: 'var(--muted)' }}>user@linux $</span>
                      <span style={{ color: 'var(--ink)' }}>{entry.cmd}</span>
                    </div>
                    {entry.outputs.map((out, oIdx) => (
                      <div
                        key={oIdx}
                        className="pl-2 break-words"
                        style={{
                          color:
                            out.tone === 'ok'
                              ? 'var(--ok)'
                              : out.tone === 'accent'
                                ? 'var(--accent-bright)'
                                : 'var(--ink-2)',
                        }}
                      >
                        {out.text}
                      </div>
                    ))}
                  </div>
                ))}

                {/* Active prompt with blinking underscore cursor */}
                <div className="flex flex-wrap items-baseline gap-1.5 break-all">
                  <span style={{ color: 'var(--muted)' }}>user@linux $</span>
                  <span style={{ color: 'var(--ink)' }}>
                    {typingCmd}
                    <span className="term-blink-cursor" style={{ color: 'var(--accent-bright)' }}>
                      _
                    </span>
                  </span>
                </div>
              </div>
            </div>

            {/* Clean Single-Row Footer Bar inside Terminal Pane */}
            <div
              className="mt-3 flex shrink-0 items-center justify-between gap-2 border-t pt-2.5 font-mono text-[10px]"
              style={{ borderColor: 'rgba(var(--accent-rgb), 0.14)', color: 'var(--muted)' }}
            >
              <span className="truncate">
                {lang === 'id'
                  ? 'PTY In-Process · 0 Port'
                  : 'In-Process PTY · 0 Ports'}
              </span>
              <span className="shrink-0 whitespace-nowrap">
                {lang === 'id' ? 'Unduh Native (Linux)' : 'Native Linux PTY'}
              </span>
            </div>
          </div>

          {/* Collapsible Right Inspector Rail (SYS | GLOBE | FILES | RADAR) */}
          {showRail && (
            <div
              className="flex min-w-0 flex-col justify-between overflow-hidden rounded-lg border p-3"
              style={{
                backgroundColor: 'rgba(10, 10, 12, 0.94)',
                borderColor: 'rgba(200, 174, 116, 0.25)',
              }}
            >
              <div>
                {/* 4 Inspector Rail Tabs */}
                <div
                  className="grid grid-cols-4 gap-1 border-b pb-2"
                  style={{ borderColor: 'rgba(var(--accent-rgb), 0.16)' }}
                  role="tablist"
                  aria-label="Inspector Rail Tabs"
                >
                  {(['SYS', 'GLOBE', 'FILES', 'RADAR'] as RailTab[]).map((tabName) => {
                    const selected = railTab === tabName
                    return (
                      <button
                        key={tabName}
                        type="button"
                        role="tab"
                        aria-selected={selected}
                        onClick={() => setRailTab(tabName)}
                        className="rounded border py-1 font-display text-[10px] font-medium tracking-[0.1em] transition-colors cursor-pointer"
                        style={{
                          backgroundColor: selected ? 'var(--accent-soft)' : 'transparent',
                          borderColor: selected ? 'var(--accent)' : 'transparent',
                          color: selected ? 'var(--accent-bright)' : 'var(--muted)',
                        }}
                      >
                        {tabName}
                      </button>
                    )
                  })}
                </div>

                {/* Rail Content */}
                <div className="mt-3">
                  {railTab === 'SYS' && (
                    <div className="space-y-3 font-mono text-[10px]">
                      {/* Dual-bank CPU bars */}
                      <div>
                        <div className="mb-1 flex justify-between" style={{ color: 'var(--muted)' }}>
                          <span>CPU DUAL-BANK</span>
                          <span style={{ color: 'var(--accent)' }}>4.5% BUDGET</span>
                        </div>
                        <div className="space-y-1.5">
                          {[
                            { name: 'C0', pct: 18 },
                            { name: 'C1', pct: 12 },
                          ].map((c) => (
                            <div key={c.name} className="flex items-center gap-2">
                              <span className="w-5" style={{ color: 'var(--muted)' }}>{c.name}</span>
                              <div className="h-1.5 flex-1 overflow-hidden rounded-full" style={{ backgroundColor: 'var(--subtle)' }}>
                                <div className="h-full rounded-full" style={{ width: `${c.pct}%`, backgroundColor: 'var(--accent)' }} />
                              </div>
                              <span className="tabular w-7 text-right" style={{ color: 'var(--ink-2)' }}>{c.pct}%</span>
                            </div>
                          ))}
                        </div>
                      </div>

                      {/* 440-dot RAM Matrix */}
                      <div>
                        <div className="mb-1.5 flex items-center justify-between" style={{ color: 'var(--muted)' }}>
                          <span>RAM MATRIX (440 DOTS)</span>
                          <span style={{ color: 'var(--ok)' }}>SWAP 0 kB</span>
                        </div>
                        <div className="grid grid-cols-20 gap-[2px] rounded border p-1.5" style={{ backgroundColor: '#05070b', borderColor: 'var(--border)' }}>
                          {ramDots.map((alpha, i) => (
                            <span
                              key={i}
                              className="block h-[3.5px] w-full rounded-[0.5px]"
                              style={{ backgroundColor: OBSIDIAN_GOLD.hex, opacity: alpha }}
                            />
                          ))}
                        </div>
                      </div>

                      {/* Selective Linux PSS Process Toplist */}
                      <div className="border-t pt-2" style={{ borderColor: 'rgba(var(--accent-rgb), 0.14)' }}>
                        <div className="mb-1 flex justify-between" style={{ color: 'var(--muted)' }}>
                          <span>TOP PROCS (SELECTIVE PSS)</span>
                          <span>MEM</span>
                        </div>
                        <div className="space-y-1">
                          <div className="flex justify-between">
                            <span style={{ color: 'var(--ink)' }}>zerta</span>
                            <span className="tabular" style={{ color: 'var(--accent)' }}>137.2M PSS</span>
                          </div>
                          <div className="flex justify-between">
                            <span style={{ color: 'var(--ink-2)' }}>bash</span>
                            <span className="tabular" style={{ color: 'var(--ink-2)' }}>4.1M PSS</span>
                          </div>
                          <div className="flex justify-between">
                            <span style={{ color: 'var(--ink-2)' }}>wayland-comp</span>
                            <span className="tabular" style={{ color: 'var(--muted)' }}>38.4M*</span>
                          </div>
                        </div>
                      </div>
                    </div>
                  )}

                  {railTab === 'GLOBE' && (
                    <div className="space-y-2.5 font-mono text-[10px]">
                      <div className="flex items-center justify-between" style={{ color: 'var(--muted)' }}>
                        <span>3D WGSL OBSIDIAN</span>
                        <span style={{ color: 'var(--accent)' }}>3,937 TILES</span>
                      </div>

                      <div className="rounded border py-1" style={{ backgroundColor: '#05070b', borderColor: 'var(--border)' }}>
                        <ObsidianGlobeCanvas
                          accentHex={OBSIDIAN_GOLD.hex}
                          brightHex={OBSIDIAN_GOLD.brightHex}
                          active={showRail && railTab === 'GLOBE'}
                        />
                      </div>

                      <p className="font-sans text-[10.5px] leading-snug" style={{ color: 'var(--ink-2)' }}>
                        {lang === 'id'
                          ? 'Memetakan peer TCP lokal aktif dari /proc memakai database GeoIP .mmdb offline — bukan sekadar hiasan.'
                          : 'Maps active local TCP peers from /proc using an offline .mmdb GeoIP database — functional visibility, not decorative.'}
                      </p>

                      <div className="border-t pt-2" style={{ borderColor: 'rgba(var(--accent-rgb), 0.14)' }}>
                        <div className="mb-1 flex justify-between" style={{ color: 'var(--muted)' }}>
                          <span>ACTIVE TCP PEERS (/proc)</span>
                          <span style={{ color: 'var(--ok)' }}>OFFLINE</span>
                        </div>
                        <div className="flex justify-between" style={{ color: 'var(--ink-2)' }}>
                          <span>127.0.0.1:0</span>
                          <span style={{ color: 'var(--muted)' }}>LOCAL ONLY</span>
                        </div>
                        <div className="mt-0.5 flex justify-between" style={{ color: 'var(--muted)' }}>
                          <span>GEOIP DB</span>
                          <span style={{ color: 'var(--accent)' }}>LOCAL .MMDB</span>
                        </div>
                      </div>
                    </div>
                  )}

                  {railTab === 'FILES' && (
                    <div className="space-y-2.5 font-mono text-[10px]">
                      <div className="flex items-center justify-between" style={{ color: 'var(--muted)' }}>
                        <span>~/.config/zerta</span>
                        <button
                          type="button"
                          onClick={() => setFsListMode((v) => !v)}
                          className="rounded border px-1.5 py-0.5 cursor-pointer"
                          style={{ borderColor: 'var(--border)', color: 'var(--accent)' }}
                        >
                          {fsListMode ? 'LIST' : 'GRID'}
                        </button>
                      </div>

                      <div className={fsListMode ? 'space-y-1' : 'grid grid-cols-2 gap-1.5'}>
                        {CONFIG_FILES.map((cf) => {
                          const selected = selectedFile === cf.name
                          return (
                            <button
                              key={cf.name}
                              type="button"
                              onClick={() => {
                                setSelectedFile(cf.name)
                                setNotice(`Safe viewer ready -> ~/.config/zerta/${cf.name} (${cf.size})`)
                              }}
                              className="flex items-center justify-between gap-1.5 truncate rounded border px-2 py-1.5 text-left transition-colors cursor-pointer"
                              style={{
                                backgroundColor: selected ? 'var(--accent-soft)' : '#05070b',
                                borderColor: selected ? 'var(--accent)' : 'var(--border)',
                                color: selected ? 'var(--ink)' : 'var(--ink-2)',
                              }}
                            >
                              <span className="truncate">{cf.name}</span>
                              {fsListMode && <span style={{ color: 'var(--muted)' }}>{cf.size}</span>}
                            </button>
                          )
                        })}
                      </div>

                      <div className="border-t pt-2 text-[9.5px]" style={{ borderColor: 'rgba(var(--accent-rgb), 0.14)', color: 'var(--muted)' }}>
                        <div>
                          {lang === 'id'
                            ? 'Viewer bawaan aman (teks, gambar, SVG, PDF) dengan batas ukuran.'
                            : 'Hardened built-in viewers (text, image, SVG, PDF) with size caps.'}
                        </div>
                        <div className="mt-1.5 flex flex-wrap gap-1">
                          {(lang === 'id'
                            ? ['Teks', 'Gambar / SVG', 'PDF Native']
                            : ['Text', 'Image / SVG', 'Native PDF']
                          ).map((badge) => (
                            <span
                              key={badge}
                              className="rounded border px-1.5 py-0.5"
                              style={{ borderColor: 'var(--border)', color: 'var(--ink-2)' }}
                            >
                              {badge}
                            </span>
                          ))}
                        </div>
                      </div>
                    </div>
                  )}

                  {railTab === 'RADAR' && (
                    <div className="space-y-2 font-mono text-[10px]">
                      <div className="mb-1 flex justify-between" style={{ color: 'var(--muted)' }}>
                        <span>SECURITY COCKPIT POSTURE</span>
                        <span style={{ color: 'var(--ok)' }}>NOMINAL</span>
                      </div>

                      <p className="font-sans text-[10.5px] leading-snug" style={{ color: 'var(--ink-2)' }}>
                        {lang === 'id'
                          ? 'Memantau proses shell aktif dan guardrail offline secara langsung.'
                          : 'Tracks the active foreground shell process and live offline guardrails.'}
                      </p>

                      {[
                        { k: 'FG PTY PROCESS', v: 'bash', c: 'var(--ink)' },
                        { k: 'SHELL CD GUARD', v: 'FAIL-CLOSED', c: 'var(--ok)' },
                        { k: 'PASTE FILTER', v: 'ALLOWLIST', c: 'var(--ok)' },
                        { k: 'LISTENING PORTS', v: '0 TCP / 0 UDP', c: 'var(--ok)' },
                        { k: 'UNSAFE RUST', v: '0 (9/9 CRATES)', c: 'var(--accent)' },
                        { k: 'LOG REDACTION', v: 'BEST-EFFORT', c: 'var(--ink-2)' },
                      ].map((row) => (
                        <div
                          key={row.k}
                          className="flex items-center justify-between rounded border px-2 py-1"
                          style={{ backgroundColor: '#05070b', borderColor: 'var(--border)' }}
                        >
                          <span style={{ color: 'var(--muted)' }}>{row.k}</span>
                          <span style={{ color: row.c }}>{row.v}</span>
                        </div>
                      ))}

                      <button
                        type="button"
                        onClick={() => {
                          setPaletteQuery('')
                          setPaletteOpen(true)
                        }}
                        className="mt-1 w-full rounded border py-1.5 text-center transition-colors hover:bg-[var(--subtle)] cursor-pointer"
                        style={{ borderColor: 'var(--accent-ring)', color: 'var(--accent)' }}
                      >
                        Open Command Palette (Ctrl+Shift+P)
                      </button>
                    </div>
                  )}
                </div>
              </div>

              <div className="mt-3 border-t pt-2 font-mono text-[9.5px]" style={{ borderColor: 'rgba(var(--accent-rgb), 0.14)', color: 'var(--muted)' }}>
                {railTab === 'GLOBE'
                  ? 'GPU redraws active only on GLOBE tab'
                  : 'Ctrl+Shift+B toggles Inspector Rail'}
              </div>
            </div>
          )}
        </div>

        {/* Interactive Command Palette Modal Overlay (Ctrl+Shift+P) */}
        {paletteOpen && (
          <div
            className="absolute inset-0 z-20 flex items-start justify-center p-4 pt-8 backdrop-blur-xs"
            style={{ backgroundColor: 'rgba(4, 6, 10, 0.72)' }}
            onClick={() => setPaletteOpen(false)}
          >
            <div
              className="w-full max-w-md overflow-hidden rounded-xl border shadow-2xl"
              style={{
                backgroundColor: '#0a0a0c',
                borderColor: 'var(--accent-ring)',
              }}
              onClick={(e) => e.stopPropagation()}
            >
              <div className="flex items-center gap-2 border-b px-3.5 py-2.5" style={{ borderColor: 'var(--border)' }}>
                <Search className="h-3.5 w-3.5" style={{ color: 'var(--accent)' }} />
                <input
                  type="text"
                  value={paletteQuery}
                  onChange={(e) => setPaletteQuery(e.target.value)}
                  placeholder={lang === 'id' ? 'Ketik perintah, tema, atau tab rail...' : 'Type a command, theme, or rail tab...'}
                  autoFocus
                  className="flex-1 bg-transparent font-mono text-xs outline-none"
                  style={{ color: 'var(--ink)' }}
                />
                <button
                  type="button"
                  onClick={() => setPaletteOpen(false)}
                  aria-label="Close Command Palette"
                  className="rounded p-0.5 hover:bg-[var(--subtle)] cursor-pointer"
                  style={{ color: 'var(--muted)' }}
                >
                  <X className="h-3.5 w-3.5" />
                </button>
              </div>
              <div className="max-h-60 overflow-y-auto p-1.5">
                {paletteCommands.map((cmd) => (
                  <button
                    key={cmd.id}
                    type="button"
                    onClick={() => {
                      cmd.run()
                      setPaletteOpen(false)
                    }}
                    className="flex w-full items-center justify-between rounded-lg px-3 py-2 text-left font-mono text-[11px] transition-colors hover:bg-[var(--subtle)] cursor-pointer"
                    style={{ color: 'var(--ink)' }}
                  >
                    <span>{cmd.label}</span>
                    <span className="text-[10px]" style={{ color: 'var(--accent)' }}>
                      {cmd.hint}
                    </span>
                  </button>
                ))}
              </div>
            </div>
          </div>
        )}
      </div>

      {/* Slim Bottom Status Strip (Command) or Compact Floating Pill (Zen) */}
      {!zenMode ? (
        <div
          className="flex flex-wrap items-center justify-between gap-2 border-t px-3.5 py-2 font-mono text-[10px]"
          style={{ backgroundColor: '#0a0a0c', borderColor: 'var(--border)' }}
        >
          <div className="flex flex-wrap items-center gap-3" style={{ color: 'var(--muted)' }}>
            <span>
              THEME: <strong style={{ color: 'var(--accent)' }}>{OBSIDIAN_GOLD.id}</strong>
            </span>
            <span className="hidden sm:inline">9 CRATES · 0 UNSAFE · 149/149 TESTS</span>
          </div>

          {notice && (
            <button
              type="button"
              onClick={() => setNotice(null)}
              title="Click to dismiss notice"
              className="inline-flex max-w-full items-center gap-1.5 truncate rounded border px-2 py-0.5 transition-colors hover:bg-[var(--subtle)] cursor-pointer"
              style={{
                backgroundColor: 'var(--accent-soft)',
                borderColor: 'var(--accent-ring)',
                color: 'var(--ink)',
              }}
            >
              <span className="truncate">{notice}</span>
              <X className="h-3 w-3 shrink-0" style={{ color: 'var(--muted)' }} />
            </button>
          )}
        </div>
      ) : (
        notice && (
          <div
            className="flex items-center justify-end border-t px-3 py-1.5 font-mono text-[10px]"
            style={{ backgroundColor: '#07090e', borderColor: 'var(--border)' }}
          >
            <button
              type="button"
              onClick={() => setNotice(null)}
              className="inline-flex items-center gap-1.5 rounded-full border px-2.5 py-0.5 cursor-pointer"
              style={{
                backgroundColor: 'var(--accent-soft)',
                borderColor: 'var(--accent-ring)',
                color: 'var(--ink)',
              }}
            >
              <span>ZEN · {notice}</span>
              <X className="h-3 w-3" />
            </button>
          </div>
        )
      )}
    </div>
  )
}
