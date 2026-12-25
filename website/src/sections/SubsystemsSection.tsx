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
import { RevealInView } from '../components/MotionPrimitives'
import { InlineCodeText, SectionHeader } from '../components/SiliconPrimitives'
import { useApp, ZERTA_THEMES } from '../context/AppContext'
import { BUILTIN_THEMES_5, INSPECTOR_TABS, LAYOUT_PRESETS, SHORTCUTS_LIST } from '../data/features'
import { pick } from '../i18n/translations'

export function SubsystemsSection() {
  const { lang, theme, setTheme } = useApp()
  const [selectedModIdx, setSelectedModIdx] = useState(0)
  const [showAllShortcuts, setShowAllShortcuts] = useState(false)

  const pillars = [
    {
      code: 'MOD-01',
      icon: Terminal,
      title: lang === 'id' ? '5 Tab PTY · OSC & Undercurl' : '5-Tab PTY · OSC & Undercurl',
      spec: 'portable-pty · alacritty_terminal',
      brief: lang === 'id' ? 'OSC 4/10/11/12 · CSI 14t · 0 port' : 'OSC 4/10/11/12 · CSI 14t · 0 ports',
      desc:
        lang === 'id'
          ? 'portable-pty + alacritty_terminal dengan antrean balasan bebas-lock, sinkron warna tema OSC 4/10/11/12, CSI 14t, DECSET 1004, undercurl bergelombang, dan 0 port jaringan.'
          : 'portable-pty + alacritty_terminal with lock-safe deferred replies, OSC 4/10/11/12 live theme queries, CSI 14t pixel size, DECSET 1004 focus events, wavy undercurl, and 0 net ports.',
    },
    {
      code: 'MOD-02',
      icon: Cpu,
      title: lang === 'id' ? 'Telemetri Non-Blocking & PSS' : 'Non-Blocking Telemetry & PSS',
      spec: 'spawn_blocking · 440-Dot RAM',
      brief: lang === 'id' ? 'CPU 2-bank · Linux PSS / * RSS' : 'Dual-bank CPU · Linux PSS / * RSS',
      desc:
        lang === 'id'
          ? 'Actor Tokio via spawn_blocking: grafik CPU 2-bank, matriks RAM 440 titik, Swap, hardware DMI, GPU DRM/hwmon, serta scan PSS Linux selektif dengan penanda * RSS jujur.'
          : 'spawn_blocking Tokio actor: dual-bank CPU charts, shuffled 440-dot RAM matrix, Swap, cached DMI hardware, optional DRM/hwmon GPU, and selective Linux PSS with honest * RSS fallback.',
    },
    {
      code: 'MOD-03',
      icon: Globe,
      title: lang === 'id' ? '3D WGSL Globe On-Demand' : 'On-Demand 3D WGSL Globe',
      spec: 'wgpu · 3,937 Hex/Pent Tiles',
      brief: lang === 'id' ? '15.745 segitiga · auto-pause GPU' : '15,745 triangles · auto-pause GPU',
      desc:
        lang === 'id'
          ? '3.937 tile hex/pent (15.745 segitiga) kontras tinggi dengan ring graticule, 6 satelit orbit, daftar peer /proc/net/tcp* offline, dan auto-pause GPU saat tab tidak aktif.'
          : 'High-contrast 3,937-tile (15,745 triangles) WGSL sphere with graticule rings, 6 orbiting satellites, offline /proc/net/tcp* peer list, and automatic GPU pause when hidden.',
    },
    {
      code: 'MOD-04',
      icon: FolderTree,
      title: lang === 'id' ? 'Filesystem CWD & Viewer Aman' : 'CWD Filesystem & Safe Viewers',
      spec: '1,664 SVG Icons · hayro PDF',
      brief: lang === 'id' ? '0.831 µs/file · TOCTOU 64 MiB cap' : '0.831 µs/file · TOCTOU 64 MiB cap',
      desc:
        lang === 'id'
          ? 'Watcher notify berbatas 10.000 entri, 1.664 ikon SVG (0.831 µs/file), fail-closed guard cd, editor teks atomik berkonfirmasi dirty, Image/SVG 64 MiB anti-bomb, dan PDF hayro.'
          : '10,000-entry capped notify watcher, 1,664 SVG icons (0.831 µs/file), fail-closed cd guard, dirty-confirmed atomic text editor, 64 MiB Image/SVG anti-bomb cap, and pure-Rust hayro PDF.',
    },
    {
      code: 'MOD-05',
      icon: Command,
      title: lang === 'id' ? 'Command, Zen & Windowed-First' : 'Command, Zen & Windowed-First',
      spec: 'Ctrl+Shift+P · Ctrl+Shift+B/Z',
      brief: lang === 'id' ? 'Titlebar OS · F11 & Minimize' : 'Native titlebar · F11 & Minimize',
      desc:
        lang === 'id'
          ? 'Default jendela resizable bertitlebar OS, tombol FS/WIN & Minimize di Top Bar, F11 bare bebas-jebak, Inspector Rail lipat (Ctrl+Shift+B), Zen (Ctrl+Shift+Z), dan Palette (Ctrl+Shift+P).'
          : 'Resizable windowed-first default with native OS titlebar, Top Bar FS/WIN & Minimize pills, unlocked bare F11, collapsible Inspector Rail (Ctrl+Shift+B), Zen (Ctrl+Shift+Z), and Palette (Ctrl+Shift+P).',
    },
    {
      code: 'MOD-06',
      icon: Palette,
      title: lang === 'id' ? '5 Tema Live · Boot <0.9d · SFX' : '5 Live Themes · <0.9s Boot · SFX',
      spec: 'SIL OFL-1.1 · 13 WAV SFX',
      brief: lang === 'id' ? 'Ganti tema instan · HUD notices' : 'Zero-restart switch · HUD notices',
      desc:
        lang === 'id'
          ? 'Ganti 5 tema VERDAMT Obsidian tanpa restart (Ctrl+Shift+T), boot kalibrasi emblem <0.9 detik, antrean HUD notice, font kustom & SIL OFL-1.1, serta 13 WAV SFX (--features audio).'
          : 'Zero-restart switching across 5 VERDAMT Obsidian themes (Ctrl+Shift+T), sub-second emblem intro, GUI notice queue, custom + SIL OFL-1.1 fonts, and 13 embedded WAV SFX cues (--features audio).',
    },
  ]

  const activeMod = pillars[selectedModIdx] ?? pillars[0]
  const ActiveModIcon = activeMod.icon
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

        {/* Sponsor-Style Seamless Running Silicon Modules Marquee */}
        <RevealInView className="mt-10">
          <div className="ic-card overflow-hidden rounded-2xl">
            <div className="ic-pin-border-top w-full" />

            {/* Architectural Bus Header Strip */}
            <div
              className="flex flex-wrap items-center justify-between gap-3 border-b px-4 py-2.5 font-mono text-[10px] uppercase tracking-[0.18em] sm:px-6"
              style={{
                borderColor: 'var(--border)',
                backgroundColor: 'rgba(5, 7, 11, 0.72)',
                color: 'var(--muted)',
              }}
            >
              <div className="flex items-center gap-2">
                <span
                  aria-hidden="true"
                  className="h-1.5 w-1.5 rounded-full"
                  style={{ backgroundColor: 'var(--accent-bright)' }}
                />
                <span style={{ color: 'var(--ink-2)' }}>
                  {lang === 'id'
                    ? 'Bus 06 Modul Terpadu · Hover untuk jeda · Klik untuk inspeksi'
                    : '06 Integrated Silicon Modules · Hover to pause · Click to inspect'}
                </span>
              </div>
              <span className="hidden sm:inline" style={{ color: 'var(--accent)' }}>
                PTY · TELEMETRY · WGSL · FILES · PALETTE · THEMES
              </span>
              <span className="sm:hidden" style={{ color: 'var(--accent)' }}>
                06 MODULES
              </span>
            </div>

            {/* Seamless Infinite Sponsor-Style Conveyor */}
            <div
              className="ticker-surface marquee-mask w-full min-w-0"
              aria-label={lang === 'id' ? 'Enam modul terpadu ZERTA' : 'Six integrated ZERTA modules'}
            >
              <div className="marquee-track">
                {[0, 1].map((half) => (
                  <div
                    key={half}
                    className="flex shrink-0 items-stretch"
                    aria-hidden={half === 1 ? true : undefined}
                  >
                    {pillars.map((item, idx) => {
                      const Icon = item.icon
                      const isSelected = selectedModIdx === idx
                      return (
                        <div key={`${half}-${item.code}`} className="flex shrink-0 items-center">
                          <button
                            type="button"
                            tabIndex={half === 1 ? -1 : 0}
                            onClick={() => setSelectedModIdx(idx)}
                            onMouseEnter={() => setSelectedModIdx(idx)}
                            className="ticker-item flex items-center gap-4 px-6 py-5 text-left cursor-pointer sm:px-8 sm:py-6"
                            style={{
                              backgroundColor: isSelected
                                ? 'rgba(var(--accent-rgb), 0.08)'
                                : 'transparent',
                            }}
                          >
                            <div
                              className="flex h-10 w-10 shrink-0 items-center justify-center rounded-lg border"
                              style={{
                                backgroundColor: isSelected
                                  ? 'var(--accent-soft)'
                                  : 'rgba(255, 255, 255, 0.025)',
                                borderColor: isSelected ? 'var(--accent)' : 'var(--border)',
                                color: isSelected ? 'var(--accent-bright)' : 'var(--accent)',
                              }}
                            >
                              <Icon className="h-4 w-4" />
                            </div>

                            <div className="whitespace-nowrap">
                              <div className="flex items-baseline gap-2">
                                <span
                                  className="font-mono text-[10px] tracking-[0.14em]"
                                  style={{ color: 'var(--muted)' }}
                                >
                                  {item.code}
                                </span>
                                <span
                                  className="font-display text-sm font-medium sm:text-base"
                                  style={{ color: 'var(--ink)' }}
                                >
                                  {item.title}
                                </span>
                              </div>
                              <div className="mt-1 flex items-center gap-2 font-mono text-[10.5px]">
                                <span style={{ color: 'var(--accent-bright)' }}>{item.spec}</span>
                                <span aria-hidden="true" style={{ color: 'var(--border-strong)' }}>
                                  ·
                                </span>
                                <span style={{ color: 'var(--muted)' }}>{item.brief}</span>
                              </div>
                            </div>
                          </button>

                          <span
                            aria-hidden="true"
                            className="h-1.5 w-1.5 shrink-0 rotate-45"
                            style={{ backgroundColor: 'var(--accent)', opacity: 0.55 }}
                          />
                        </div>
                      )
                    })}
                  </div>
                ))}
              </div>
            </div>

            {/* Active Module Detail Readout Strip (keeps all 6 full specs 1 hover/click away) */}
            <div
              className="flex flex-col justify-between gap-3 border-t px-4 py-4 sm:flex-row sm:items-center sm:px-6"
              style={{
                borderColor: 'var(--border)',
                backgroundColor: 'rgba(7, 9, 14, 0.9)',
              }}
            >
              <div className="flex min-w-0 items-start gap-3">
                <div
                  className="mt-0.5 flex h-7 w-7 shrink-0 items-center justify-center rounded-md border"
                  style={{
                    backgroundColor: 'var(--accent-soft)',
                    borderColor: 'var(--accent-ring)',
                    color: 'var(--accent-bright)',
                  }}
                >
                  <ActiveModIcon className="h-3.5 w-3.5" />
                </div>
                <div className="min-w-0">
                  <div className="flex flex-wrap items-center gap-2">
                    <span className="font-mono text-[10px]" style={{ color: 'var(--accent)' }}>
                      {activeMod.code}
                    </span>
                    <span className="font-display text-sm font-medium" style={{ color: 'var(--ink)' }}>
                      {activeMod.title}
                    </span>
                  </div>
                  <p className="mt-1 text-xs leading-relaxed sm:text-[13px]" style={{ color: 'var(--ink-2)' }}>
                    {activeMod.desc}
                  </p>
                </div>
              </div>

              <div className="flex shrink-0 flex-wrap items-center gap-1.5">
                {pillars.map((m, idx) => {
                  const selected = idx === selectedModIdx
                  return (
                    <button
                      key={m.code}
                      type="button"
                      onClick={() => setSelectedModIdx(idx)}
                      aria-label={`Inspect ${m.title}`}
                      className="rounded border px-2 py-1 font-mono text-[10px] transition-colors cursor-pointer"
                      style={{
                        backgroundColor: selected ? 'var(--accent-soft)' : 'var(--code-bg)',
                        borderColor: selected ? 'var(--accent)' : 'var(--border)',
                        color: selected ? 'var(--accent-bright)' : 'var(--muted)',
                      }}
                    >
                      0{idx + 1}
                    </button>
                  )
                })}
              </div>
            </div>
          </div>
        </RevealInView>

        {/* Live 5-Theme Switcher + Layouts + Inspector Rail Workbench */}
        <RevealInView className="mt-8">
          <div className="ic-card overflow-hidden rounded-2xl">
            <div className="ic-pin-border-top w-full" />
            <div className="p-6 sm:p-8">
              <div
                className="flex flex-wrap items-center justify-between gap-4 border-b pb-6"
                style={{ borderColor: 'var(--border)' }}
              >
                <div>
                  <div
                    className="inline-flex items-center gap-2 font-mono text-[11px] uppercase tracking-[0.16em]"
                    style={{ color: 'var(--accent)' }}
                  >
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
                  <div
                    className="mb-3 inline-flex items-center gap-2 font-mono text-[11px] uppercase tracking-[0.14em]"
                    style={{ color: 'var(--muted)' }}
                  >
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

                  {/* Audio SFX note */}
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
                  <div
                    className="mb-3 flex items-center justify-between font-mono text-[11px] uppercase tracking-[0.14em]"
                    style={{ color: 'var(--muted)' }}
                  >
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
