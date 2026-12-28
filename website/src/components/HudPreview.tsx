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

type HudTab = 0 | 1 | 2 | 3 | 4
type RailTab = 'SYS' | 'GLOBE' | 'FILES' | 'RADAR'

type BiText = { en: string; id: string }

type TermLine =
  | { kind: 'prompt'; cmd: string; cwd?: string }
  | { kind: 'kv'; key: string; value: BiText; hint?: BiText; tone?: 'accent' | 'ok' | 'muted' }
  | { kind: 'check'; text: BiText; badge?: string; tone?: 'ok' | 'accent' }
  | { kind: 'warn'; text: BiText }
  | { kind: 'undercurl'; text: BiText }

const TAB_DEFS: {
  label: string
  fgProc: string
  cwd: string
  summary: BiText
  lines: TermLine[]
}[] = [
  {
    label: '01 MAIN',
    fgProc: 'bash',
    cwd: '~/.config/zerta',
    summary: {
      en: 'Config validation & zero listening ports — the shell runs locally inside the app.',
      id: 'Validasi konfigurasi & nol port terbuka — shell berjalan lokal di dalam aplikasi.',
    },
    lines: [
      { kind: 'prompt', cmd: 'zerta --check-config', cwd: '~' },
      {
        kind: 'kv',
        key: 'workspace',
        value: { en: `ZERTA v${WORKSPACE_VERSION} · 9 Rust crates`, id: `ZERTA v${WORKSPACE_VERSION} · 9 crate Rust` },
        hint: { en: '0 unsafe code', id: '0 kode unsafe' },
        tone: 'accent',
      },
      {
        kind: 'kv',
        key: 'layout & theme',
        value: { en: 'Command · verdamt-obsidian', id: 'Command · verdamt-obsidian' },
        hint: { en: 'windowed · 17 shortcuts', id: 'windowed · 17 shortcut' },
      },
      {
        kind: 'kv',
        key: 'gpu & colors',
        value: { en: '0.4 ms cached GL pre-check', id: 'pra-cek GL cache 0.4 ms' },
        hint: { en: 'live theme color sync', id: 'sinkron warna tema live' },
      },
      { kind: 'prompt', cmd: 'ss -tulnp | grep zerta', cwd: '~' },
      {
        kind: 'check',
        text: {
          en: '0 listening TCP/UDP ports — PTY runs directly in-process',
          id: '0 port TCP/UDP terbuka — PTY berjalan langsung in-process',
        },
        badge: '0 PORTS',
        tone: 'ok',
      },
      {
        kind: 'undercurl',
        text: {
          en: 'editor diagnostics & full keyboard shortcuts active in PTY',
          id: 'diagnostik editor & pintasan keyboard lengkap aktif di PTY',
        },
      },
    ],
  },
  {
    label: '02 BENCH',
    fgProc: 'phase8_bench',
    cwd: '~/Zerta',
    summary: {
      en: 'Measured render speed and memory footprint on a live Linux Wayland desktop.',
      id: 'Kecepatan render dan pemakaian memori terukur di desktop Wayland Linux nyata.',
    },
    lines: [
      { kind: 'prompt', cmd: 'cargo run --release --example phase8_bench', cwd: '~/Zerta' },
      {
        kind: 'kv',
        key: 'terminal frame',
        value: { en: '0.21 ms (p50)', id: '0.21 ms (p50)' },
        hint: { en: '120×36 cells at 1.25× HiDPI', id: '120×36 sel pada 1.25× HiDPI' },
        tone: 'accent',
      },
      {
        kind: 'kv',
        key: 'full 1080p HUD',
        value: { en: '0.75 ms (p50)', id: '0.75 ms (p50)' },
        hint: { en: '4.5% of a 60 FPS frame budget', id: '4.5% dari budget frame 60 FPS' },
        tone: 'accent',
      },
      {
        kind: 'kv',
        key: 'ANSI throughput',
        value: { en: '57.4 MiB/s', id: '57.4 MiB/s' },
        hint: { en: 'TrueColor burst stream', id: 'stream burst TrueColor' },
      },
      {
        kind: 'kv',
        key: 'file icon lookup',
        value: { en: '0.831 µs / file', id: '0.831 µs / file' },
        hint: { en: '1,664 bundled SVG icons', id: '1.664 ikon SVG bawaan' },
      },
      {
        kind: 'check',
        text: {
          en: 'Wayland GUI RAM: 142.8 MiB RSS · 137.2 MiB PSS · 0 kB Swap',
          id: 'RAM GUI Wayland: 142.8 MiB RSS · 137.2 MiB PSS · 0 kB Swap',
        },
        badge: 'VERIFIED',
        tone: 'ok',
      },
    ],
  },
  {
    label: '03 AUDIT',
    fgProc: 'cargo-test',
    cwd: '~/Zerta',
    summary: {
      en: 'Memory safety, shell quoting, safe file viewers, and CI parser fuzzing.',
      id: 'Keamanan memori, proteksi quoting shell, viewer file aman, dan fuzzing parser CI.',
    },
    lines: [
      { kind: 'prompt', cmd: 'cargo test --workspace && cargo audit', cwd: '~/Zerta' },
      {
        kind: 'check',
        text: {
          en: 'Zero unsafe Rust enforced across every crate',
          id: 'Nol unsafe Rust ditegakkan di seluruh crate',
        },
        badge: '9/9 CRATES',
        tone: 'ok',
      },
      {
        kind: 'check',
        text: {
          en: 'File path quoting stays safe in POSIX shells',
          id: 'Quoting path file aman di seluruh shell POSIX',
        },
        badge: 'PASS',
        tone: 'ok',
      },
      {
        kind: 'check',
        text: {
          en: 'Folder click guard blocks cd while a command is busy',
          id: 'Guard klik folder menahan cd saat perintah sedang berjalan',
        },
        badge: 'PASS',
        tone: 'ok',
      },
      {
        kind: 'check',
        text: {
          en: 'Built-in viewers cap file size & block mid-read file swaps',
          id: 'Viewer bawaan membatasi ukuran & mencegah file berubah saat dibaca',
        },
        badge: 'PASS',
        tone: 'ok',
      },
      {
        kind: 'check',
        text: {
          en: 'ANSI parser fuzzing verified in CI (1,000,000 iterations)',
          id: 'Fuzzing parser ANSI lulus di CI (1.000.000 iterasi)',
        },
        badge: '1M ITERS',
        tone: 'ok',
      },
      {
        kind: 'check',
        text: {
          en: '149/149 workspace tests (+12 audio) · 0 RustSec advisories',
          id: '149/149 test workspace (+12 audio) · 0 advisory RustSec',
        },
        badge: 'CLEAN',
        tone: 'accent',
      },
    ],
  },
  {
    label: '04 PRIVACY',
    fgProc: 'zerta',
    cwd: '~',
    summary: {
      en: 'Offline-first defaults — no background pings or external lookups unless enabled.',
      id: 'Default offline ketat — tanpa ping latar belakang atau lookup eksternal kecuali diaktifkan.',
    },
    lines: [
      { kind: 'prompt', cmd: 'zerta --print-privacy-report', cwd: '~' },
      {
        kind: 'kv',
        key: 'network posture',
        value: { en: 'strict offline-first', id: 'strict offline-first' },
        hint: { en: '0 listening ports', id: '0 port listening' },
        tone: 'ok',
      },
      {
        kind: 'kv',
        key: 'ping probe',
        value: { en: 'disabled (opt-in)', id: 'nonaktif (opt-in)' },
        hint: { en: 'manual TCP check only', id: 'hanya cek TCP manual' },
      },
      {
        kind: 'kv',
        key: 'external IP lookup',
        value: { en: 'disabled (opt-in)', id: 'nonaktif (opt-in)' },
        hint: { en: 'no auto geolocation calls', id: 'tanpa panggilan lokasi otomatis' },
      },
      {
        kind: 'kv',
        key: 'update check',
        value: { en: 'disabled', id: 'nonaktif' },
        hint: { en: 'zero startup GitHub pings', id: 'nol ping GitHub saat start' },
      },
      {
        kind: 'kv',
        key: 'GeoIP database',
        value: { en: 'local .mmdb file only', id: 'file .mmdb lokal saja' },
        hint: { en: 'maps /proc peers offline', id: 'memetakan peer /proc offline' },
      },
      {
        kind: 'kv',
        key: 'log redaction',
        value: { en: 'enabled', id: 'aktif' },
        hint: { en: 'scrubs secrets in crash logs', id: 'menyensor rahasia di log crash' },
        tone: 'accent',
      },
    ],
  },
  {
    label: '05 v0.2 SPEC',
    fgProc: 'less',
    cwd: '~/Zerta/docs',
    summary: {
      en: 'Planned next: human approval gates for AI agents, Split Panes, and lineage tracking.',
      id: 'Rencana berikutnya: gerbang persetujuan agen AI, Split Panes, dan pelacakan lineage.',
    },
    lines: [
      { kind: 'prompt', cmd: 'ls docs/provenance-model.md docs/policy-format.md', cwd: '~/Zerta/docs' },
      {
        kind: 'warn',
        text: {
          en: 'DRAFT SPEC — planned for 0.2.x+, not shipped in v0.1.11 yet',
          id: 'DRAF SPESIFIKASI — rencana untuk 0.2.x+, belum ada di binary v0.1.11',
        },
      },
      {
        kind: 'kv',
        key: 'v0.2.0 gate',
        value: {
          en: 'Claude Code approval prompt over a private 0600 local socket',
          id: 'Prompt persetujuan Claude Code lewat socket lokal privat 0600',
        },
        tone: 'accent',
      },
      {
        kind: 'kv',
        key: 'v0.2.1–0.2.2',
        value: {
          en: 'Agent vs. human command tagging, TOML risk rules & Split Panes',
          id: 'Label perintah agen vs. manusia, aturan risiko TOML & Split Panes',
        },
      },
      {
        kind: 'kv',
        key: 'v0.3.0 Gurita',
        value: {
          en: 'Causal lineage graph showing which agent ran each process or file edit',
          id: 'Graf lineage yang memetakan agen pemicu tiap proses & perubahan file',
        },
      },
      {
        kind: 'kv',
        key: 'v0.4.0 sensor',
        value: {
          en: 'Optional eBPF helper binary (keeps the 9 core crates 0-unsafe)',
          id: 'Helper eBPF opsional terpisah (9 crate inti tetap 0-unsafe)',
        },
        tone: 'ok',
      },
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
  const [activeTab, setActiveTab] = useState<HudTab>(0)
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
  const clock = useClockString()

  const showRail = railOpen && !zenMode
  const activeTabDef = TAB_DEFS[activeTab]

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

  const kvToneColor = (tone?: 'accent' | 'ok' | 'muted') => {
    if (tone === 'ok') return 'var(--ok)'
    if (tone === 'accent') return 'var(--accent-bright)'
    return 'var(--ink)'
  }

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

          {/* Desktop 5 PTY Tabs inline */}
          <div className="ml-1.5 hidden items-center gap-1 lg:flex" role="tablist" aria-label="PTY Tabs">
            {TAB_DEFS.map((t, idx) => {
              const active = activeTab === idx
              return (
                <button
                  key={t.label}
                  type="button"
                  role="tab"
                  aria-selected={active}
                  onClick={() => setActiveTab(idx as HudTab)}
                  className="whitespace-nowrap rounded border px-2 py-0.5 font-mono text-[10px] tracking-[0.06em] transition-colors cursor-pointer"
                  style={{
                    backgroundColor: active ? 'var(--accent)' : 'rgba(255,255,255,0.02)',
                    color: active ? '#050609' : 'var(--ink-2)',
                    borderColor: active ? 'var(--accent)' : 'var(--border)',
                    fontWeight: active ? 700 : 400,
                  }}
                >
                  {t.label}
                </button>
              )
            })}
          </div>
        </div>

        {/* Row 2 (Mobile): Clean single-row horizontal scrollable PTY tabs */}
        <div
          className="no-scrollbar flex flex-nowrap items-center gap-1.5 overflow-x-auto pb-0.5 lg:hidden"
          role="tablist"
          aria-label="PTY Tabs Mobile"
        >
          {TAB_DEFS.map((t, idx) => {
            const active = activeTab === idx
            return (
              <button
                key={t.label}
                type="button"
                role="tab"
                aria-selected={active}
                onClick={() => setActiveTab(idx as HudTab)}
                className="shrink-0 whitespace-nowrap rounded border px-2.5 py-1 font-mono text-[10px] tracking-[0.05em] transition-colors cursor-pointer"
                style={{
                  backgroundColor: active ? 'var(--accent)' : 'rgba(255,255,255,0.02)',
                  color: active ? '#050609' : 'var(--ink-2)',
                  borderColor: active ? 'var(--accent)' : 'var(--border)',
                  fontWeight: active ? 700 : 400,
                }}
              >
                {t.label}
              </button>
            )
          })}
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
          {/* Wide Terminal Viewport with Antique-Gold Corner Brackets */}
          <div
            className="hud-corner-frame flex min-h-[290px] min-w-0 flex-col justify-between overflow-hidden rounded-lg border p-3 sm:min-h-[330px] sm:p-4"
            style={{
              backgroundColor: 'rgba(7, 7, 9, 0.96)',
              borderColor: 'rgba(200, 174, 116, 0.28)',
            }}
          >
            <div className="min-w-0">
              {/* Sub-header inside PTY pane */}
              <div
                className="mb-2.5 flex flex-wrap items-center justify-between gap-2 border-b pb-2 font-mono text-[10px]"
                style={{ borderColor: 'rgba(var(--accent-rgb), 0.14)', color: 'var(--muted)' }}
              >
                <div className="flex items-center gap-2">
                  <Terminal className="h-3.5 w-3.5" style={{ color: 'var(--accent)' }} />
                  <span style={{ color: 'var(--ink-2)' }}>{activeTabDef.label}</span>
                  <span>·</span>
                  <span>cwd: {activeTabDef.cwd}</span>
                </div>
                <div className="flex items-center gap-2">
                  <span>fg: {activeTabDef.fgProc}</span>
                  <span style={{ color: 'var(--accent)' }}>
                    {zenMode ? 'ZEN 100%' : showRail ? 'COMMAND ~74%' : 'EXPANDED 100%'}
                  </span>
                </div>
              </div>

              {/* Plain-language tab context strip */}
              <div
                className="mb-3 rounded-md border px-2.5 py-1.5 text-[11px] leading-snug sm:text-xs"
                style={{
                  backgroundColor: 'rgba(200, 174, 116, 0.055)',
                  borderColor: 'rgba(200, 174, 116, 0.16)',
                  color: 'var(--ink-2)',
                }}
              >
                {activeTabDef.summary[lang]}
              </div>

              {/* Clean structured terminal output */}
              <div className="max-w-full space-y-2 pb-1 font-mono text-[10.5px] leading-relaxed sm:text-[11.5px]">
                {activeTabDef.lines.map((line, idx) => {
                  if (line.kind === 'prompt') {
                    return (
                      <div key={idx} className={`flex flex-wrap items-baseline gap-1.5 ${idx > 0 ? 'pt-1.5' : ''}`}>
                        <span style={{ color: 'var(--muted)' }}>
                          user@linux:{line.cwd ?? activeTabDef.cwd}$
                        </span>
                        <span className="font-semibold" style={{ color: 'var(--accent-bright)' }}>
                          {line.cmd}
                        </span>
                      </div>
                    )
                  }
                  if (line.kind === 'warn') {
                    return (
                      <div
                        key={idx}
                        className="rounded border px-2.5 py-1 text-[10.5px]"
                        style={{
                          backgroundColor: 'var(--warn-soft)',
                          borderColor: 'rgba(224, 164, 88, 0.3)',
                          color: 'var(--warn)',
                        }}
                      >
                        {line.text[lang]}
                      </div>
                    )
                  }
                  if (line.kind === 'check') {
                    const color = line.tone === 'accent' ? 'var(--accent-bright)' : 'var(--ok)'
                    return (
                      <div
                        key={idx}
                        className="flex items-start justify-between gap-2 pl-2"
                      >
                        <div className="flex min-w-0 items-start gap-2">
                          <span className="shrink-0 font-semibold" style={{ color }}>✓</span>
                          <span style={{ color: line.tone === 'accent' ? 'var(--accent-bright)' : 'var(--ink)' }}>
                            {line.text[lang]}
                          </span>
                        </div>
                        {line.badge && (
                          <span
                            className="shrink-0 rounded border px-1.5 py-0.5 text-[9px] tracking-[0.06em]"
                            style={{
                              backgroundColor: line.tone === 'accent' ? 'var(--accent-soft)' : 'var(--ok-soft)',
                              borderColor: line.tone === 'accent' ? 'var(--accent-ring)' : 'rgba(111, 195, 154, 0.28)',
                              color,
                            }}
                          >
                            {line.badge}
                          </span>
                        )}
                      </div>
                    )
                  }
                  if (line.kind === 'undercurl') {
                    return (
                      <div key={idx} className="pl-2" style={{ color: 'var(--ink-2)' }}>
                        <span style={{ color: 'var(--muted)' }}>diag: </span>
                        <span className="term-undercurl" style={{ color: 'var(--ink)' }}>
                          wavy undercurl
                        </span>
                        <span> · {line.text[lang]}</span>
                      </div>
                    )
                  }
                  return (
                    <div
                      key={idx}
                      className="flex flex-col gap-0.5 pl-2 sm:flex-row sm:items-baseline sm:gap-3"
                    >
                      <span className="shrink-0 sm:w-36" style={{ color: 'var(--muted)' }}>
                        {line.key}
                      </span>
                      <span className="min-w-0 flex-1">
                        <span className="font-medium" style={{ color: kvToneColor(line.tone) }}>
                          {line.value[lang]}
                        </span>
                        {line.hint && (
                          <span className="ml-2 text-[10px]" style={{ color: 'var(--muted)' }}>
                            · {line.hint[lang]}
                          </span>
                        )}
                      </span>
                    </div>
                  )
                })}

                <div className="flex items-center gap-1.5 pt-2" style={{ color: 'var(--accent-bright)' }}>
                  <span>user@linux:{activeTabDef.cwd}$</span>
                  <span
                    className="inline-block h-3.5 w-2 animate-pulse"
                    style={{ backgroundColor: OBSIDIAN_GOLD.hex }}
                  />
                </div>
              </div>
            </div>

            {/* Interactive Quick Action Bar inside Terminal */}
            <div
              className="mt-4 flex flex-wrap items-center justify-between gap-2 border-t pt-2.5 font-mono text-[10px]"
              style={{ borderColor: 'rgba(var(--accent-rgb), 0.14)' }}
            >
              <div className="flex flex-wrap items-center gap-1.5">
                <span style={{ color: 'var(--muted)' }}>
                  {lang === 'id' ? 'Coba:' : 'Try:'}
                </span>
                {[
                  { label: '--check-config', tab: 0 as HudTab },
                  { label: 'phase8_bench', tab: 1 as HudTab },
                  { label: 'cargo test', tab: 2 as HudTab },
                  { label: 'privacy-report', tab: 3 as HudTab },
                  { label: 'v0.2 spec', tab: 4 as HudTab },
                ].map((cmd) => (
                  <button
                    key={cmd.label}
                    type="button"
                    onClick={() => setActiveTab(cmd.tab)}
                    className="rounded border px-2 py-0.5 transition-colors hover:bg-[var(--subtle)] cursor-pointer"
                    style={{
                      backgroundColor: activeTab === cmd.tab ? 'var(--accent-soft)' : 'transparent',
                      borderColor: activeTab === cmd.tab ? 'var(--accent-ring)' : 'var(--border)',
                      color: activeTab === cmd.tab ? 'var(--accent-bright)' : 'var(--ink-2)',
                    }}
                  >
                    {cmd.label}
                  </button>
                ))}
              </div>
              <span style={{ color: 'var(--muted)' }}>
                {lang === 'id' ? 'Preview Web Interaktif · Unduh Native untuk PTY Asli' : 'Interactive Web Preview · Download Native for Real PTY'}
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
                        { k: 'FG PTY PROCESS', v: activeTabDef.fgProc, c: 'var(--ink)' },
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
