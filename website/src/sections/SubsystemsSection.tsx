import { useState } from 'react'
import {
  ChevronDown,
  ChevronUp,
  Command,
  Cpu,
  FolderTree,
  Globe,
  Keyboard,
  LayoutGrid,
  Palette,
  Terminal,
  Volume2,
} from 'lucide-react'
import { RevealInView, StaggerGrid, StaggerItem } from '../components/MotionPrimitives'
import { InlineCodeText, SectionHeader } from '../components/SiliconPrimitives'
import { useApp, ZERTA_THEMES } from '../context/AppContext'
import { BUILTIN_THEMES_5, INSPECTOR_TABS, LAYOUT_PRESETS, SHORTCUTS_LIST } from '../data/features'
import { pick } from '../i18n/translations'

export function SubsystemsSection() {
  const { lang, theme, setTheme } = useApp()
  const [showAllShortcuts, setShowAllShortcuts] = useState(false)

  const pillars = [
    {
      code: 'MOD-01',
      icon: Terminal,
      title: lang === 'id' ? '5 Tab PTY · OSC & Undercurl' : '5-Tab PTY · OSC & Undercurl',
      desc:
        lang === 'id'
          ? 'portable-pty + alacritty_terminal dengan antrean balasan bebas-lock, sinkron warna tema OSC 4/10/11/12, CSI 14t, DECSET 1004, undercurl bergelombang, dan 0 port jaringan.'
          : 'portable-pty + alacritty_terminal with lock-safe deferred replies, OSC 4/10/11/12 live theme queries, CSI 14t pixel size, DECSET 1004 focus events, wavy undercurl, and 0 net ports.',
    },
    {
      code: 'MOD-02',
      icon: Cpu,
      title: lang === 'id' ? 'Telemetri Non-Blocking & PSS' : 'Non-Blocking Telemetry & PSS',
      desc:
        lang === 'id'
          ? 'Actor Tokio via spawn_blocking: grafik CPU 2-bank, matriks RAM 440 titik, Swap, hardware DMI, GPU DRM/hwmon, serta scan PSS Linux selektif dengan penanda * RSS jujur.'
          : 'spawn_blocking Tokio actor: dual-bank CPU charts, shuffled 440-dot RAM matrix, Swap, cached DMI hardware, optional DRM/hwmon GPU, and selective Linux PSS with honest * RSS fallback.',
    },
    {
      code: 'MOD-03',
      icon: Globe,
      title: lang === 'id' ? '3D WGSL Globe On-Demand' : 'On-Demand 3D WGSL Globe',
      desc:
        lang === 'id'
          ? '3.937 tile hex/pent (15.745 segitiga) kontras tinggi dengan ring graticule, 6 satelit orbit, daftar peer /proc/net/tcp* offline, dan auto-pause GPU saat tab tidak aktif.'
          : 'High-contrast 3,937-tile (15,745 triangles) WGSL sphere with graticule rings, 6 orbiting satellites, offline /proc/net/tcp* peer list, and automatic GPU pause when hidden.',
    },
    {
      code: 'MOD-04',
      icon: FolderTree,
      title: lang === 'id' ? 'Filesystem CWD & Viewer Aman' : 'CWD Filesystem & Safe Viewers',
      desc:
        lang === 'id'
          ? 'Watcher notify berbatas 10.000 entri, 1.664 ikon SVG (0.831 µs/file), fail-closed guard cd, editor teks atomik berkonfirmasi dirty, Image/SVG 64 MiB anti-bomb, dan PDF hayro.'
          : '10,000-entry capped notify watcher, 1,664 SVG icons (0.831 µs/file), fail-closed cd guard, dirty-confirmed atomic text editor, 64 MiB Image/SVG anti-bomb cap, and pure-Rust hayro PDF.',
    },
    {
      code: 'MOD-05',
      icon: Command,
      title: lang === 'id' ? 'Command, Zen & Windowed-First' : 'Command, Zen & Windowed-First',
      desc:
        lang === 'id'
          ? 'Default jendela resizable bertitlebar OS, tombol FS/WIN & Minimize di Top Bar, F11 bare bebas-jebak, Inspector Rail lipat (Ctrl+Shift+B), Zen (Ctrl+Shift+Z), dan Palette (Ctrl+Shift+P).'
          : 'Resizable windowed-first default with native OS titlebar, Top Bar FS/WIN & Minimize pills, unlocked bare F11, collapsible Inspector Rail (Ctrl+Shift+B), Zen (Ctrl+Shift+Z), and Palette (Ctrl+Shift+P).',
    },
    {
      code: 'MOD-06',
      icon: Palette,
      title: lang === 'id' ? '5 Tema Live · Boot <0.9d · SFX' : '5 Live Themes · <0.9s Boot · SFX',
      desc:
        lang === 'id'
          ? 'Ganti 5 tema VERDAMT Obsidian tanpa restart (Ctrl+Shift+T), boot kalibrasi emblem <0.9 detik, antrean HUD notice, font kustom & SIL OFL-1.1, serta 13 WAV SFX (--features audio).'
          : 'Zero-restart switching across 5 VERDAMT Obsidian themes (Ctrl+Shift+T), sub-second emblem intro, GUI notice queue, custom + SIL OFL-1.1 fonts, and 13 embedded WAV SFX cues (--features audio).',
    },
  ]

  const visibleShortcuts = showAllShortcuts ? SHORTCUTS_LIST : SHORTCUTS_LIST.slice(0, 5)

  return (
    <section id="subsystems" className="relative z-10 py-14 sm:py-18">
      <div className="mx-auto max-w-7xl px-5 sm:px-8 lg:px-12">
        <RevealInView>
          <SectionHeader
            bus="01"
            eyebrow={lang === 'id' ? 'Subsistem & Ergonomi' : 'Subsystems & Craft'}
            title={
              lang === 'id'
                ? 'Enam modul terpadu, satu binary native bebas WebView.'
                : 'Six integrated modules, one native binary with zero WebView.'
            }
            subtitle={
              lang === 'id'
                ? 'Setiap subsistem dirancang seperti blok IC terisolasi dengan kontrol privasi ketat, shortcut ramah terminal, dan efisiensi CPU/GPU nyata.'
                : 'Every subsystem is engineered as an isolated module with strict offline defaults, terminal-safe shortcuts, and measurable CPU/GPU discipline.'
            }
          />
        </RevealInView>

        {/* 6 Subsystem IC Cards */}
        <StaggerGrid className="mt-10 grid gap-4 md:grid-cols-2 lg:grid-cols-3">
          {pillars.map((item) => {
            const Icon = item.icon
            return (
              <StaggerItem key={item.code}>
                <div className="ic-card flex h-full flex-col rounded-xl p-6">
                  <div className="flex items-center justify-between">
                    <div
                      className="flex h-9 w-9 items-center justify-center rounded-lg border"
                      style={{
                        backgroundColor: 'var(--accent-soft)',
                        borderColor: 'var(--accent-ring)',
                        color: 'var(--accent-bright)',
                      }}
                    >
                      <Icon className="h-4 w-4" />
                    </div>
                    <span className="font-mono text-[10px] tracking-[0.16em]" style={{ color: 'var(--muted)' }}>
                      {item.code}
                    </span>
                  </div>
                  <h3 className="mt-4 font-display text-base font-medium" style={{ color: 'var(--ink)' }}>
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

        {/* Live 5-Theme Switcher + Layouts + Inspector Rail Workbench */}
        <RevealInView className="mt-10">
          <div className="ic-card overflow-hidden rounded-2xl">
            <div className="ic-pin-border-top w-full" />
            <div className="p-6 sm:p-8">
              <div className="flex flex-wrap items-center justify-between gap-4 border-b pb-6" style={{ borderColor: 'var(--border)' }}>
                <div>
                  <div className="inline-flex items-center gap-2 font-mono text-[11px] uppercase tracking-[0.16em]" style={{ color: 'var(--accent)' }}>
                    <Palette className="h-3.5 w-3.5" />
                    <span>{lang === 'id' ? '5 Tema Terkurasi · Live Switch' : '5 Curated Themes · Live Switch'}</span>
                  </div>
                  <p className="mt-1.5 text-sm" style={{ color: 'var(--ink-2)' }}>
                    {lang === 'id'
                      ? 'Klik tema di kanan untuk langsung mengganti warna jalur prosesor & kokpit halaman ini.'
                      : 'Click any curated theme to hot-switch both the living processor bus and the interactive cockpit live.'}
                  </p>
                </div>

                <div className="flex flex-wrap gap-2">
                  {ZERTA_THEMES.map((t) => {
                    const selected = theme === t.id
                    return (
                      <button
                        key={t.id}
                        type="button"
                        onClick={() => setTheme(t.id)}
                        className="inline-flex items-center gap-2 rounded-lg border px-3 py-1.5 font-mono text-xs transition-colors cursor-pointer"
                        style={{
                          backgroundColor: selected ? 'var(--accent-soft)' : 'var(--code-bg)',
                          borderColor: selected ? t.hex : 'var(--border)',
                          color: selected ? 'var(--ink)' : 'var(--ink-2)',
                        }}
                      >
                        <span className="h-2.5 w-2.5 rounded-full" style={{ backgroundColor: t.hex }} />
                        <span>{t.label}</span>
                      </button>
                    )
                  })}
                </div>
              </div>

              <div className="mt-6 grid gap-6 lg:grid-cols-2">
                {/* 2 Declarative Layouts */}
                <div>
                  <div className="mb-3 inline-flex items-center gap-2 font-mono text-[11px] uppercase tracking-[0.14em]" style={{ color: 'var(--muted)' }}>
                    <LayoutGrid className="h-3.5 w-3.5" style={{ color: 'var(--accent)' }} />
                    <span>{lang === 'id' ? '2 Mode Workspace Deklaratif' : '2 Declarative Workspace Modes'}</span>
                  </div>
                  <div className="space-y-3">
                    {LAYOUT_PRESETS.map((preset) => (
                      <div
                        key={preset.name}
                        className="rounded-xl border p-4"
                        style={{ backgroundColor: 'var(--code-bg)', borderColor: 'var(--border)' }}
                      >
                        <div className="flex items-center justify-between gap-2">
                          <span className="font-mono text-xs font-semibold" style={{ color: 'var(--accent-bright)' }}>
                            LayoutPreset::{preset.name}
                          </span>
                          <kbd
                            className="rounded border px-2 py-0.5 font-mono text-[10px]"
                            style={{ borderColor: 'var(--border)', color: 'var(--muted)' }}
                          >
                            {preset.shortcut}
                          </kbd>
                        </div>
                        <p className="mt-2 text-xs leading-relaxed sm:text-[13px]" style={{ color: 'var(--ink-2)' }}>
                          {pick(preset.desc, lang)}
                        </p>
                      </div>
                    ))}
                  </div>

                  {/* Audio SFX & Theme TOML badges */}
                  <div
                    className="mt-3 flex flex-wrap items-center justify-between gap-2 rounded-xl border px-4 py-3 text-xs"
                    style={{ backgroundColor: 'var(--code-bg)', borderColor: 'var(--border)' }}
                  >
                    <div className="flex items-center gap-2" style={{ color: 'var(--ink-2)' }}>
                      <Volume2 className="h-3.5 w-3.5 shrink-0" style={{ color: 'var(--accent)' }} />
                      <span>
                        {lang === 'id'
                          ? '13 WAV SFX opsional (--features audio) + Password Mask (Ctrl+Shift+M)'
                          : '13 optional WAV SFX (--features audio) + Password Audio Mask (Ctrl+Shift+M)'}
                      </span>
                    </div>
                  </div>
                </div>

                {/* 4 Collapsible Inspector Rail Tabs */}
                <div>
                  <div className="mb-3 flex items-center justify-between font-mono text-[11px] uppercase tracking-[0.14em]" style={{ color: 'var(--muted)' }}>
                    <span>{lang === 'id' ? 'Inspector Rail Lipat (4 Tab)' : 'Collapsible Inspector Rail (4 Tabs)'}</span>
                    <span style={{ color: 'var(--accent)' }}>Ctrl+Shift+B</span>
                  </div>
                  <div className="grid gap-2.5 sm:grid-cols-2">
                    {INSPECTOR_TABS.map((t) => (
                      <div
                        key={t.name}
                        className="rounded-xl border p-3.5"
                        style={{ backgroundColor: 'var(--code-bg)', borderColor: 'var(--border)' }}
                      >
                        <div className="flex items-center gap-2">
                          <span
                            className="rounded px-1.5 py-0.5 font-mono text-[10px] font-semibold"
                            style={{ backgroundColor: 'var(--accent-soft)', color: 'var(--accent-bright)' }}
                          >
                            {t.name}
                          </span>
                          <span className="text-xs font-semibold" style={{ color: 'var(--ink)' }}>
                            {pick(t.title, lang)}
                          </span>
                        </div>
                        <p className="mt-2 text-xs leading-relaxed" style={{ color: 'var(--ink-2)' }}>
                          <InlineCodeText text={pick(t.desc, lang)} />
                        </p>
                      </div>
                    ))}
                  </div>

                  <div className="mt-3 flex flex-wrap gap-1.5">
                    {BUILTIN_THEMES_5.map((name) => (
                      <span
                        key={name}
                        className="rounded border px-2 py-0.5 font-mono text-[10px]"
                        style={{
                          backgroundColor: 'var(--code-bg)',
                          borderColor: name === theme ? 'var(--accent-ring)' : 'var(--border)',
                          color: name === theme ? 'var(--accent-bright)' : 'var(--muted)',
                        }}
                      >
                        {name}.toml
                      </span>
                    ))}
                  </div>
                </div>
              </div>
            </div>
          </div>
        </RevealInView>

        {/* Compact Terminal-Safe Shortcuts Plate */}
        <RevealInView className="mt-8">
          <div className="ic-card overflow-hidden rounded-2xl">
            <div
              className="flex flex-wrap items-center justify-between gap-3 border-b px-6 py-4"
              style={{ borderColor: 'var(--border)' }}
            >
              <div className="flex items-center gap-2.5">
                <Keyboard className="h-4 w-4" style={{ color: 'var(--accent)' }} />
                <h3 className="font-display text-base font-medium" style={{ color: 'var(--ink)' }}>
                  {lang === 'id'
                    ? 'Pintasan Keyboard Aman-Terminal (shortcuts.toml)'
                    : 'Terminal-Safe Default Shortcuts (shortcuts.toml)'}
                </h3>
              </div>
              <button
                type="button"
                onClick={() => setShowAllShortcuts((v) => !v)}
                className="inline-flex items-center gap-1.5 rounded-lg border px-3 py-1.5 font-mono text-[11px] transition-colors hover:bg-[var(--subtle)] cursor-pointer"
                style={{ borderColor: 'var(--border)', color: 'var(--accent)' }}
              >
                <span>
                  {showAllShortcuts
                    ? lang === 'id'
                      ? 'Ringkas'
                      : 'Show fewer'
                    : lang === 'id'
                      ? `Lihat semua (${SHORTCUTS_LIST.length})`
                      : `Expand all (${SHORTCUTS_LIST.length})`}
                </span>
                {showAllShortcuts ? <ChevronUp className="h-3.5 w-3.5" /> : <ChevronDown className="h-3.5 w-3.5" />}
              </button>
            </div>

            <div className="overflow-x-auto">
              <table className="w-full text-left text-xs sm:text-sm">
                <tbody className="divide-y" style={{ borderColor: 'var(--border)' }}>
                  {visibleShortcuts.map((s) => (
                    <tr key={s.action}>
                      <td
                        className="whitespace-nowrap px-6 py-3 font-mono text-xs"
                        style={{ color: 'var(--accent-bright)' }}
                      >
                        {s.keys}
                      </td>
                      <td
                        className="hidden whitespace-nowrap px-4 py-3 font-mono text-[11px] sm:table-cell"
                        style={{ color: 'var(--muted)' }}
                      >
                        {s.action}
                      </td>
                      <td className="px-6 py-3 text-xs sm:text-[13px]" style={{ color: 'var(--ink-2)' }}>
                        <InlineCodeText text={pick(s.desc, lang)} />
                      </td>
                    </tr>
                  ))}
                </tbody>
              </table>
            </div>
          </div>
        </RevealInView>
      </div>
    </section>
  )
}
