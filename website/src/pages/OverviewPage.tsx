import {
  ArrowRight,
  ArrowUpRight,
  Cpu,
  Download,
  FolderTree,
  Globe,
  Keyboard,
  Lock,
  Palette,
  ShieldCheck,
  Terminal,
} from 'lucide-react'
import { HudPreview } from '../components/HudPreview'
import { ParallaxFloat, RevealInView, StaggerGrid, StaggerItem } from '../components/MotionPrimitives'
import { useApp } from '../context/AppContext'
import { REPO_URL } from '../data/releases'

export function OverviewPage() {
  const { lang, navigate } = useApp()

  const proofMetrics = [
    {
      value: '43 MB',
      label: lang === 'id' ? 'Single Binary Native' : 'Single Native Binary',
      sub: lang === 'id' ? 'Termasuk font, 1.664 ikon, audio SFX & PDF' : 'Includes fonts, 1,664 icons, SFX & PDF engine',
    },
    {
      value: '142.8 MiB',
      label: lang === 'id' ? 'Live Wayland GUI RSS' : 'Live Wayland GUI RSS',
      sub: lang === 'id' ? '0 kB swap di laptop kelas 4 GiB RAM' : '0 kB swap on a 4 GiB RAM laptop',
    },
    {
      value: '0 Sockets',
      label: lang === 'id' ? 'Nol Listener TCP/UDP' : 'Zero TCP/UDP Listeners',
      sub: lang === 'id' ? 'PTY in-process, strict offline-first' : 'In-process PTY, strict offline-first defaults',
    },
    {
      value: '107 / 107',
      label: lang === 'id' ? 'Tes & Audit Lulus' : 'Tests & Security Gates',
      sub: lang === 'id' ? '0 unsafe code · 0 advisories RustSec' : '0 unsafe blocks · 0 RustSec advisories',
    },
  ]

  const pillars = [
    {
      icon: Terminal,
      title: lang === 'id' ? '5 Tab PTY In-Process' : '5-Tab In-Process PTY',
      desc:
        lang === 'id'
          ? 'Dibangun di atas portable-pty + alacritty_terminal dengan ANSI/256/TrueColor, 1.500 baris scrollback, mouse SGR/X10, dan pelacakan /proc langsung tanpa WebSocket localhost.'
          : 'Built on portable-pty + alacritty_terminal with ANSI/256/TrueColor, 1,500-line scrollback, SGR/X10 mouse reporting, and direct /proc tracking with zero localhost WebSockets.',
    },
    {
      icon: Cpu,
      title: lang === 'id' ? 'Telemetri Sistem Real-Time' : 'Real-Time System Telemetry',
      desc:
        lang === 'id'
          ? 'Actor Tokio terpadu: grafik CPU dual-bank 50 ms/px, matriks RAM 440 titik, Swap, DMI hardware, baterai, GPU DRM/hwmon, serta modal Active Processes 8 kolom.'
          : 'Unified Tokio actor: dual-bank 50 ms/px CPU charts, shuffled 440-dot RAM matrix, Swap, cached DMI hardware, battery, optional DRM/hwmon GPU, and 8-column Active Processes modal.',
    },
    {
      icon: Globe,
      title: lang === 'id' ? '3D WGSL Globe & Network' : '3D WGSL Globe & Network',
      desc:
        lang === 'id'
          ? 'Pipeline 3D WGSL native merender 3.937 tile ENCOM (15.745 segitiga) + 6 satelit, grafik trafik cermin 70 ms/px, dan kebijakan strict offline-first dengan GeoIP lokal.'
          : 'Native 3D WGSL pipeline rendering 3,937 ENCOM tiles (15,745 triangles) + 6 satellites, mirrored 70 ms/px traffic charts, and strict offline-first policy with local GeoIP.',
    },
    {
      icon: FolderTree,
      title: lang === 'id' ? 'Filesystem & Viewer Aman' : 'Filesystem & Safe Viewers',
      desc:
        lang === 'id'
          ? 'Watcher notify sinkron CWD, 1.664 ikon SVG (resvg 0.796 µs/file), FuzzyFinder, editor teks atomik, viewer gambar/SVG, serta pembaca PDF pure-Rust (hayro).'
          : 'CWD-synced notify watcher, 1,664 SVG icons (resvg at 0.796 µs/file), FuzzyFinder, atomic UTF-8 text editor, Image/SVG viewer, and pure-Rust PDF reader (hayro).',
    },
    {
      icon: Keyboard,
      title: lang === 'id' ? 'Keyboard Virtual 19 Layout' : '19-Layout Virtual Keyboard',
      desc:
        lang === 'id'
          ? '19 layout multibahasa (en-WORKMAN diperbaiki), 13 mode dead-key + Yunani, mirroring tombol fisik, hold-repeat 400ms/70ms, dan Password Mode (Ctrl+Shift+P).'
          : '19 multi-language layouts (repaired en-WORKMAN), 13 dead-key modes + Greek, live physical key mirroring, 400ms/70ms hold-repeat, and Password Mode (Ctrl+Shift+P).',
    },
    {
      icon: Palette,
      title: lang === 'id' ? '21 Tema × 6 Preset Live' : '21 Themes × 6 Live Presets',
      desc:
        lang === 'id'
          ? 'Ganti tema & preset layout langsung tanpa memutus sesi shell (Ctrl+Shift+T), tipografi SIL OFL-1.1 Saira + Fira Mono/Code, dan 13 audio SFX WAV bawaan.'
          : 'Hot-switch themes and layout presets instantaneously without restarting shells (Ctrl+Shift+T), bundled SIL OFL-1.1 Saira + Fira Mono/Code fonts, and 13 embedded WAV SFX cues.',
    },
  ]

  return (
    <div>
      {/* Hero */}
      <section className="border-b" style={{ borderColor: 'var(--border)' }}>
        <div className="mx-auto max-w-7xl px-6 py-16 sm:px-10 sm:py-22 lg:px-12">
          <div className="max-w-3xl">
            <div className="flex flex-wrap items-center gap-2.5">
              <span
                className="inline-flex items-center gap-1.5 rounded-full border px-3 py-1 font-mono text-[11px] font-medium"
                style={{
                  backgroundColor: 'var(--accent-soft)',
                  borderColor: 'var(--accent-ring)',
                  color: 'var(--accent)',
                }}
              >
                <ShieldCheck className="h-3.5 w-3.5" />
                <span>v0.1.0 · Linux x86_64 · Rust Native</span>
              </span>
              <span
                className="inline-flex items-center gap-1.5 rounded-full border px-3 py-1 font-mono text-[11px]"
                style={{
                  backgroundColor: 'var(--surface)',
                  borderColor: 'var(--border)',
                  color: 'var(--muted)',
                }}
              >
                <Lock className="h-3 w-3" />
                <span>forbid(unsafe_code)</span>
              </span>
            </div>

            <h1
              className="mt-6 font-display text-4xl font-medium tracking-tight sm:text-5xl lg:text-[58px] lg:leading-[1.06]"
              style={{ color: 'var(--ink)' }}
            >
              {lang === 'id'
                ? 'Terminal desktop sci-fi native Rust. Tanpa Electron.'
                : 'A Rust-native sci-fi desktop terminal. Zero Electron.'}
            </h1>

            <p className="mt-5 max-w-2xl text-base leading-relaxed sm:text-lg" style={{ color: 'var(--ink-2)' }}>
              {lang === 'id'
                ? 'ZERTA menyatukan emulator terminal 5-tab, monitor sistem & jaringan dengan globe 3D WGSL, browser filesystem + viewer bawaan, dan keyboard virtual 19 layout ke dalam satu binary native 43 MB yang offline-first.'
                : 'ZERTA combines a 5-tab PTY terminal, real-time system & network monitor with a 3D WGSL globe, CWD-synced filesystem viewers, and a 19-layout virtual keyboard inside a single 43 MB offline-first native binary.'}
            </p>

            <div className="mt-8 flex flex-wrap items-center gap-3">
              <button
                type="button"
                onClick={() => navigate('download')}
                className="inline-flex items-center gap-2 rounded-lg px-5 py-3 text-sm font-semibold transition-opacity hover:opacity-90 cursor-pointer"
                style={{ backgroundColor: 'var(--btn-bg)', color: 'var(--btn-fg)' }}
              >
                <Download className="h-4 w-4" />
                <span>{lang === 'id' ? 'Unduh ZERTA v0.1.0' : 'Download ZERTA v0.1.0'}</span>
              </button>

              <button
                type="button"
                onClick={() => navigate('architecture')}
                className="inline-flex items-center gap-2 rounded-lg border px-5 py-3 text-sm font-medium transition-colors hover:bg-[var(--subtle)] cursor-pointer"
                style={{
                  backgroundColor: 'var(--surface)',
                  borderColor: 'var(--border-strong)',
                  color: 'var(--ink)',
                }}
              >
                <span>{lang === 'id' ? 'Arsitektur & Keamanan' : 'Architecture & Security'}</span>
                <ArrowRight className="h-4 w-4" style={{ color: 'var(--accent)' }} />
              </button>

              <a
                href={REPO_URL}
                target="_blank"
                rel="noreferrer"
                className="inline-flex items-center gap-1.5 rounded-lg border px-4 py-3 text-sm transition-colors hover:bg-[var(--subtle)]"
                style={{
                  backgroundColor: 'transparent',
                  borderColor: 'var(--border)',
                  color: 'var(--ink-2)',
                }}
              >
                <span>GitHub</span>
                <ArrowUpRight className="h-4 w-4" />
              </a>
            </div>
          </div>

          {/* Interactive HUD Preview */}
          <ParallaxFloat offset={16} scaleIn className="mt-12">
            <HudPreview />
          </ParallaxFloat>

          {/* 4 Verified Metric Cards */}
          <StaggerGrid className="mt-10 grid gap-4 sm:grid-cols-2 lg:grid-cols-4">
            {proofMetrics.map((m) => (
              <StaggerItem key={m.label}>
                <div className="zerta-card h-full rounded-xl p-5">
                  <div className="font-display text-2xl font-medium" style={{ color: 'var(--accent)' }}>
                    {m.value}
                  </div>
                  <div className="mt-1 text-sm font-semibold" style={{ color: 'var(--ink)' }}>
                    {m.label}
                  </div>
                  <p className="mt-1.5 text-xs leading-relaxed" style={{ color: 'var(--muted)' }}>
                    {m.sub}
                  </p>
                </div>
              </StaggerItem>
            ))}
          </StaggerGrid>
        </div>
      </section>

      {/* Core Subsystems Grid */}
      <section className="mx-auto max-w-7xl px-6 py-16 sm:px-10 sm:py-20 lg:px-12">
        <RevealInView className="max-w-2xl">
          <div className="font-mono text-xs uppercase tracking-[0.14em]" style={{ color: 'var(--accent)' }}>
            {lang === 'id' ? 'Subsistem Terpadu' : 'Integrated Subsystems'}
          </div>
          <h2 className="mt-2 font-display text-2xl font-medium sm:text-3xl" style={{ color: 'var(--ink)' }}>
            {lang === 'id'
              ? 'Dibangun ulang sepenuhnya untuk kecepatan, stabilitas, dan keamanan.'
              : 'Rebuilt from scratch for speed, stability, and security.'}
          </h2>
          <p className="mt-3 text-sm leading-relaxed sm:text-base" style={{ color: 'var(--ink-2)' }}>
            {lang === 'id'
              ? 'Setiap modul terisolasi dalam crate Rust terpisah tanpa ketergantungan WebView atau runtime JavaScript.'
              : 'Every subsystem is isolated in its own Rust crate with zero WebView, Chromium, or Node.js overhead.'}
          </p>
        </RevealInView>

        <StaggerGrid className="mt-10 grid gap-5 md:grid-cols-2 lg:grid-cols-3">
          {pillars.map((item) => {
            const Icon = item.icon
            return (
              <StaggerItem key={item.title}>
                <div className="zerta-card flex h-full flex-col rounded-xl p-6">
                  <div
                    className="flex h-9 w-9 items-center justify-center rounded-lg border"
                    style={{
                      backgroundColor: 'var(--accent-soft)',
                      borderColor: 'var(--accent-ring)',
                      color: 'var(--accent)',
                    }}
                  >
                    <Icon className="h-4 w-4" />
                  </div>
                  <h3 className="mt-4 text-base font-semibold" style={{ color: 'var(--ink)' }}>
                    {item.title}
                  </h3>
                  <p className="mt-2 text-sm leading-relaxed" style={{ color: 'var(--ink-2)' }}>
                    {item.desc}
                  </p>
                </div>
              </StaggerItem>
            )
          })}
        </StaggerGrid>
      </section>
    </div>
  )
}
