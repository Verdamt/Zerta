import { useEffect, useMemo, useRef, useState } from 'react'
import { Monitor, ShieldCheck, Terminal } from 'lucide-react'
import { useApp, ZERTA_THEMES, type ZertaThemeId } from '../context/AppContext'

type HudTab = 0 | 1 | 2 | 3

const TAB_DEFS: { label: string; lines: string[] }[] = [
  {
    label: 'MAIN SHELL',
    lines: [
      'Welcome to ZERTA v0.1.0 - Rust Native',
      'oblivion@zerta:~$ zerta --check-config',
      '  product="ZERTA" version="0.1.0" offline_first=true audio_feature=true',
      '  theme=tron layout=Standard fonts="Saira Medium / Fira Mono" shortcuts=14',
      'oblivion@zerta:~$ ss -tulnp | grep zerta',
      '  (0 listening TCP/UDP sockets — in-process PTY verified)',
    ],
  },
  {
    label: '#2 - bench',
    lines: [
      'oblivion@zerta:~/ZERTA$ cargo run --release --example phase8_bench',
      '  icon_match_1000_files        p50:    795.65 us   (0.796 us/file)',
      '  terminal_parse_1mb_ansi      p50: 17,110.50 us   (58.4 MiB/s)',
      '  ram_440_update_10k           p50:    321.87 us   (32.2 ns/update)',
      '  globe_mesh_parse_3937_tiles  p50:  5,910.12 us   (15,745 tris)',
      '  Live Wayland GUI RSS: 142.8 MiB (0 kB swap) · Binary: 43 MB',
    ],
  },
  {
    label: '#3 - audit',
    lines: [
      'oblivion@zerta:~/ZERTA$ cargo test --test phase8_security_audit',
      '  test shell_quoting_round_trips_through_real_posix_sh ... ok',
      '  test adversarial_directory_neutralizes_fifos_and_loops ... ok',
      '  test hostile_terminal_escape_stream_stays_bounded ... ok',
      '  test zero_listening_tcp_and_udp_sockets_live ... ok',
      '  test workspace_enforces_forbid_unsafe_code ... ok  [107/107 PASS]',
    ],
  },
  {
    label: '#4 - install',
    lines: [
      'oblivion@zerta:~$ sudo apt install ./zerta_0.1.0_amd64.deb',
      '  Setting up zerta (0.1.0) ...',
      '  Installed /usr/bin/zerta + Hicolor icons (16..512px) + .desktop',
      'oblivion@zerta:~$ zerta --renderer opengl --windowed',
      '  Active wgpu adapter: Mesa Intel(R) HD Graphics 4400 [Gl]',
      '  Initialized 3D WGSL ENCOM Globe (3,937 tiles, 15,745 triangles)',
    ],
  },
]

const MINI_KB_ROWS = [
  ['Q', 'W', 'E', 'R', 'T', 'Y', 'U', 'I', 'O', 'P'],
  ['A', 'S', 'D', 'F', 'G', 'H', 'J', 'K', 'L', 'ENT'],
  ['Z', 'X', 'C', 'V', 'B', 'N', 'M', 'SPACE', 'CLR'],
]

const THEME_FILES: { name: string; themeId: ZertaThemeId }[] = [
  { name: 'tron.toml', themeId: 'tron' },
  { name: 'blade.toml', themeId: 'blade' },
  { name: 'nord.toml', themeId: 'nord' },
  { name: 'matrix.toml', themeId: 'matrix' },
  { name: 'red.toml', themeId: 'red' },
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

function GlobeCanvas({ accentHex }: { accentHex: string }) {
  const canvasRef = useRef<HTMLCanvasElement | null>(null)

  useEffect(() => {
    const canvas = canvasRef.current
    if (!canvas) return
    const ctx = canvas.getContext('2d')
    if (!ctx) return

    // Precompute deterministic Fibonacci sphere points (~240 geodesic tiles)
    const pts: { x: number; y: number; z: number }[] = []
    const count = 240
    const golden = Math.PI * (3 - Math.sqrt(5))
    for (let i = 0; i < count; i++) {
      const y = 1 - (i / (count - 1)) * 2
      const r = Math.sqrt(Math.max(0, 1 - y * y))
      const theta = golden * i
      pts.push({ x: Math.cos(theta) * r, y, z: Math.sin(theta) * r })
    }

    let raf = 0
    let angle = 0
    const reduced = window.matchMedia('(prefers-reduced-motion: reduce)').matches

    const draw = () => {
      const w = canvas.width
      const h = canvas.height
      const cx = w / 2
      const cy = h / 2
      const rad = Math.min(w, h) * 0.4

      ctx.clearRect(0, 0, w, h)

      // Subtle latitude ring
      ctx.strokeStyle = accentHex
      ctx.globalAlpha = 0.16
      ctx.lineWidth = 1
      ctx.beginPath()
      ctx.arc(cx, cy, rad, 0, Math.PI * 2)
      ctx.stroke()

      const cosA = Math.cos(angle)
      const sinA = Math.sin(angle)
      const tilt = 0.28
      const cosT = Math.cos(tilt)
      const sinT = Math.sin(tilt)

      ctx.fillStyle = accentHex
      for (const p of pts) {
        const rx = p.x * cosA - p.z * sinA
        const rz0 = p.x * sinA + p.z * cosA
        const ry = p.y * cosT - rz0 * sinT
        const rz = p.y * sinT + rz0 * cosT
        const depth = (rz + 1) * 0.5
        ctx.globalAlpha = 0.1 + depth * 0.72
        const sx = cx + rx * rad
        const sy = cy + ry * rad
        const size = depth > 0.62 ? 2.1 : 1.35
        ctx.fillRect(sx - size * 0.5, sy - size * 0.5, size, size)
      }

      // Orbiting satellite marker
      const satX = cx + Math.cos(angle * 2.1) * rad * 1.12
      const satY = cy + Math.sin(angle * 2.1) * rad * 0.42
      ctx.globalAlpha = 0.9
      ctx.beginPath()
      ctx.arc(satX, satY, 2.2, 0, Math.PI * 2)
      ctx.fill()

      if (!reduced) {
        angle += 0.009
        raf = window.requestAnimationFrame(draw)
      }
    }

    draw()
    return () => window.cancelAnimationFrame(raf)
  }, [accentHex])

  return <canvas ref={canvasRef} width={180} height={132} className="mx-auto block h-[110px] w-[150px]" />
}

export function HudPreview() {
  const { lang, theme, setTheme } = useApp()
  const [activeTab, setActiveTab] = useState<HudTab>(0)
  const [typed, setTyped] = useState('zerta --renderer opengl')
  const [blinkKey, setBlinkKey] = useState<string | null>(null)
  const clock = useClockString()

  const activeHex = useMemo(
    () => ZERTA_THEMES.find((t) => t.id === theme)?.hex ?? '#aacfd1',
    [theme],
  )

  // Deterministic 440-dot RAM matrix layout (matches ZERTA's 40x11 RAMwatcher)
  const ramDots = useMemo(() => {
    const arr: number[] = []
    let seed = 0x5a455254
    for (let i = 0; i < 160; i++) {
      seed = (seed * 1664525 + 1013904223) >>> 0
      const v = seed % 100
      arr.push(v < 36 ? 0.95 : v < 62 ? 0.34 : 0.1)
    }
    return arr
  }, [])

  const handleKeyPress = (k: string) => {
    setBlinkKey(k)
    window.setTimeout(() => setBlinkKey((cur) => (cur === k ? null : cur)), 140)
    if (k === 'CLR') {
      setTyped('')
    } else if (k === 'SPACE') {
      setTyped((prev) => (prev.length < 36 ? `${prev} ` : prev))
    } else if (k === 'ENT') {
      setActiveTab((prev) => (((prev + 1) % 4) as HudTab))
    } else {
      setTyped((prev) => (prev.length < 36 ? `${prev}${k.toLowerCase()}` : prev))
    }
  }

  return (
    <div
      className="overflow-hidden rounded-2xl border"
      style={{
        borderColor: 'var(--border-strong)',
        boxShadow: 'var(--shadow-frame)',
        backgroundColor: '#06090e',
      }}
    >
      {/* Clean Window Title Strip */}
      <div
        className="flex flex-wrap items-center justify-between gap-2 border-b px-4 py-2.5 text-[11px]"
        style={{ backgroundColor: '#0c1015', borderColor: 'var(--border)' }}
      >
        <div className="flex items-center gap-2.5">
          <Monitor className="h-3.5 w-3.5" style={{ color: 'var(--accent)' }} />
          <span className="font-display font-medium tracking-[0.12em]" style={{ color: 'var(--ink)' }}>
            ZERTA v0.1.0
          </span>
          <span className="font-mono text-[10px]" style={{ color: 'var(--muted)' }}>
            · {theme.toUpperCase()} · 16:9
          </span>
        </div>

        <div className="flex items-center gap-2 font-mono text-[10.5px]" style={{ color: 'var(--muted)' }}>
          <ShieldCheck className="h-3.5 w-3.5" style={{ color: 'var(--ok)' }} />
          <span>
            {lang === 'id'
              ? 'Preview Interaktif Web · Unduh App Native untuk PTY & WGSL Asli'
              : 'Interactive Web Preview · Download Native App for Real PTY & WGSL'}
          </span>
        </div>
      </div>

      {/* Main HUD Grid */}
      <div className="hud-dot-bg p-3 sm:p-4">
        <div className="grid gap-3 lg:grid-cols-[190px_1fr_190px]">
          {/* Left Column: SYSTEM */}
          <div
            className="flex flex-col justify-between gap-3 rounded-lg border p-3"
            style={{ backgroundColor: 'rgba(10, 14, 19, 0.82)', borderColor: 'rgba(var(--accent-rgb), 0.22)' }}
          >
            <div>
              <div className="flex items-center justify-between border-b pb-1 font-display text-[10px] tracking-[0.14em]" style={{ borderColor: 'rgba(var(--accent-rgb), 0.2)', color: 'var(--accent)' }}>
                <span>PANEL</span>
                <span>SYSTEM</span>
              </div>
              <div className="mt-2.5 text-center font-display text-2xl font-light tracking-[0.12em]" style={{ color: 'var(--accent)' }}>
                {clock}
              </div>
              <div className="mt-2 grid grid-cols-3 gap-1 border-t pt-2 text-center font-mono text-[9.5px]" style={{ borderColor: 'rgba(var(--accent-rgb), 0.14)' }}>
                <div>
                  <div style={{ color: 'var(--muted)' }}>TYPE</div>
                  <div style={{ color: 'var(--ink)' }}>linux</div>
                </div>
                <div>
                  <div style={{ color: 'var(--muted)' }}>RSS</div>
                  <div style={{ color: 'var(--ink)' }}>142M</div>
                </div>
                <div>
                  <div style={{ color: 'var(--muted)' }}>SWAP</div>
                  <div style={{ color: 'var(--ok)' }}>0 kB</div>
                </div>
              </div>
            </div>

            {/* Mini RAM Dot Matrix */}
            <div>
              <div className="mb-1.5 flex items-center justify-between font-mono text-[9.5px]" style={{ color: 'var(--muted)' }}>
                <span>MEMORY MATRIX</span>
                <span style={{ color: 'var(--accent)' }}>440 DOTS</span>
              </div>
              <div className="grid grid-cols-20 gap-[2px]">
                {ramDots.map((alpha, idx) => (
                  <span
                    key={idx}
                    className="block h-[3.5px] w-[3.5px] rounded-[0.5px]"
                    style={{ backgroundColor: activeHex, opacity: alpha }}
                  />
                ))}
              </div>
            </div>

            <div className="border-t pt-2 font-mono text-[9.5px]" style={{ borderColor: 'rgba(var(--accent-rgb), 0.14)', color: 'var(--ink-2)' }}>
              <div className="mb-1 flex justify-between" style={{ color: 'var(--muted)' }}>
                <span>TOP PROCS</span>
                <span>CPU</span>
              </div>
              <div className="flex justify-between">
                <span>zerta</span>
                <span style={{ color: 'var(--accent)' }}>1.8%</span>
              </div>
              <div className="flex justify-between">
                <span>bash</span>
                <span>0.2%</span>
              </div>
              <div className="flex justify-between">
                <span>wgpu-gl</span>
                <span>0.9%</span>
              </div>
            </div>
          </div>

          {/* Center Column: TERMINAL + MINI KEYBOARD */}
          <div className="flex flex-col gap-3">
            <div
              className="hud-chamfer border p-3"
              style={{
                backgroundColor: 'rgba(7, 10, 15, 0.92)',
                borderColor: 'rgba(var(--accent-rgb), 0.35)',
              }}
            >
              {/* 4 Clickable Tabs */}
              <div className="mb-2.5 flex flex-wrap gap-1.5 border-b pb-2" style={{ borderColor: 'rgba(var(--accent-rgb), 0.18)' }}>
                {TAB_DEFS.map((t, i) => {
                  const isActive = activeTab === i
                  return (
                    <button
                      key={t.label}
                      type="button"
                      onClick={() => setActiveTab(i as HudTab)}
                      className="rounded-sm border px-2.5 py-1 font-display text-[10px] tracking-[0.1em] transition-colors cursor-pointer"
                      style={{
                        backgroundColor: isActive ? activeHex : 'transparent',
                        color: isActive ? '#06090e' : 'var(--accent)',
                        borderColor: 'rgba(var(--accent-rgb), 0.32)',
                        fontWeight: isActive ? 600 : 400,
                      }}
                    >
                      {t.label}
                    </button>
                  )
                })}
              </div>

              {/* Simulated Terminal Lines */}
              <div className="min-h-[146px] space-y-1 font-mono text-[11px] leading-relaxed sm:text-[11.5px]">
                {TAB_DEFS[activeTab].lines.map((line, i) => (
                  <div
                    key={i}
                    className="truncate"
                    style={{
                      color:
                        i === 0 || line.includes('oblivion@zerta')
                          ? 'var(--accent)'
                          : line.includes('PASS') || line.includes('0 listening')
                            ? 'var(--ok)'
                            : 'var(--ink-2)',
                    }}
                  >
                    {line}
                  </div>
                ))}
                <div className="flex items-center gap-1 pt-1" style={{ color: 'var(--accent)' }}>
                  <Terminal className="h-3 w-3 shrink-0" />
                  <span>oblivion@zerta:~$</span>
                  <span style={{ color: 'var(--ink)' }}>{typed}</span>
                  <span
                    className="inline-block h-3.5 w-1.5 animate-pulse"
                    style={{ backgroundColor: activeHex }}
                  />
                </div>
              </div>
            </div>

            {/* Bottom Interactive Strip: Theme Filesystem + Mini Virtual Keyboard */}
            <div className="grid gap-3 sm:grid-cols-[1fr_1.45fr]">
              {/* Mini Filesystem Theme Switcher */}
              <div
                className="rounded-lg border p-2.5"
                style={{ backgroundColor: 'rgba(10, 14, 19, 0.82)', borderColor: 'rgba(var(--accent-rgb), 0.2)' }}
              >
                <div className="mb-2 flex items-center justify-between font-display text-[9.5px] tracking-[0.12em]" style={{ color: 'var(--muted)' }}>
                  <span>FILESYSTEM · ~/.config/zerta/themes</span>
                </div>
                <div className="grid grid-cols-2 gap-1.5">
                  {THEME_FILES.map((tf) => {
                    const active = theme === tf.themeId
                    return (
                      <button
                        key={tf.name}
                        type="button"
                        onClick={() => setTheme(tf.themeId)}
                        className="truncate rounded border px-2 py-1 text-left font-mono text-[10px] transition-colors cursor-pointer"
                        style={{
                          backgroundColor: active ? 'var(--accent-soft)' : 'transparent',
                          borderColor: active ? activeHex : 'rgba(var(--accent-rgb), 0.16)',
                          color: active ? 'var(--ink)' : 'var(--ink-2)',
                        }}
                      >
                        {tf.name}
                      </button>
                    )
                  })}
                </div>
              </div>

              {/* Mini Clickable Virtual Keyboard */}
              <div
                className="rounded-lg border p-2.5"
                style={{ backgroundColor: 'rgba(10, 14, 19, 0.82)', borderColor: 'rgba(var(--accent-rgb), 0.2)' }}
              >
                <div className="mb-1.5 flex items-center justify-between font-display text-[9.5px] tracking-[0.12em]" style={{ color: 'var(--muted)' }}>
                  <span>VIRTUAL KEYBOARD · 19 LAYOUTS</span>
                  <span>en-US</span>
                </div>
                <div className="space-y-1">
                  {MINI_KB_ROWS.map((row, ri) => (
                    <div key={ri} className="flex gap-1">
                      {row.map((k) => {
                        const lit = blinkKey === k
                        return (
                          <button
                            key={k}
                            type="button"
                            onClick={() => handleKeyPress(k)}
                            className={`rounded-[3px] border py-1 font-mono text-[9.5px] transition-colors cursor-pointer ${
                              k === 'SPACE' ? 'flex-[2.4]' : k === 'ENT' || k === 'CLR' ? 'flex-[1.3]' : 'flex-1'
                            }`}
                            style={{
                              backgroundColor: lit ? activeHex : 'rgba(var(--accent-rgb), 0.04)',
                              color: lit ? '#06090e' : 'var(--accent)',
                              borderColor: 'rgba(var(--accent-rgb), 0.24)',
                            }}
                          >
                            {k}
                          </button>
                        )
                      })}
                    </div>
                  ))}
                </div>
              </div>
            </div>
          </div>

          {/* Right Column: NETWORK & 3D GLOBE */}
          <div
            className="flex flex-col justify-between gap-3 rounded-lg border p-3"
            style={{ backgroundColor: 'rgba(10, 14, 19, 0.82)', borderColor: 'rgba(var(--accent-rgb), 0.22)' }}
          >
            <div>
              <div className="flex items-center justify-between border-b pb-1 font-display text-[10px] tracking-[0.14em]" style={{ borderColor: 'rgba(var(--accent-rgb), 0.2)', color: 'var(--accent)' }}>
                <span>PANEL</span>
                <span>NETWORK</span>
              </div>
              <div className="mt-2.5 grid grid-cols-2 gap-1.5 font-mono text-[9.5px]">
                <div>
                  <div style={{ color: 'var(--muted)' }}>PRIVACY</div>
                  <div style={{ color: 'var(--ok)' }}>OFFLINE-1ST</div>
                </div>
                <div>
                  <div style={{ color: 'var(--muted)' }}>SOCKETS</div>
                  <div style={{ color: 'var(--ink)' }}>0 LISTEN</div>
                </div>
              </div>
            </div>

            <div>
              <div className="mb-1 flex items-center justify-between font-mono text-[9px]" style={{ color: 'var(--muted)' }}>
                <span>WORLD VIEW</span>
                <span>3,937 TILES</span>
              </div>
              <GlobeCanvas accentHex={activeHex} />
            </div>

            <div className="border-t pt-2 font-mono text-[9.5px]" style={{ borderColor: 'rgba(var(--accent-rgb), 0.14)' }}>
              <div className="flex justify-between" style={{ color: 'var(--muted)' }}>
                <span>PING PROBE</span>
                <span>DISABLED</span>
              </div>
              <div className="mt-0.5 flex justify-between" style={{ color: 'var(--muted)' }}>
                <span>EXT IP</span>
                <span>OPT-IN</span>
              </div>
              <div className="mt-0.5 flex justify-between" style={{ color: 'var(--muted)' }}>
                <span>GEOIP DB</span>
                <span style={{ color: 'var(--accent)' }}>LOCAL .MMDB</span>
              </div>
            </div>
          </div>
        </div>
      </div>
    </div>
  )
}
