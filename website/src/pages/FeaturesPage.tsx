import { Command, FileCode2, Keyboard, LayoutGrid, Palette, Volume2 } from 'lucide-react'
import { RevealInView, StaggerGrid, StaggerItem } from '../components/MotionPrimitives'
import { useApp, ZERTA_THEMES } from '../context/AppContext'
import {
  BUILTIN_THEMES_21,
  DEAD_KEY_MODES_13,
  KEYBOARD_LAYOUTS_19,
  LAYOUT_PRESETS,
  SHORTCUTS_14,
} from '../data/features'
import { pick } from '../i18n/translations'

export function FeaturesPage() {
  const { lang, theme, setTheme } = useApp()

  return (
    <div>
      {/* Header */}
      <section className="border-b" style={{ borderColor: 'var(--border)' }}>
        <div className="mx-auto max-w-7xl px-6 py-16 sm:px-10 sm:py-20 lg:px-12">
          <div className="max-w-3xl">
            <span
              className="inline-flex items-center gap-1.5 rounded-full border px-3 py-1 font-mono text-[11px]"
              style={{
                backgroundColor: 'var(--accent-soft)',
                borderColor: 'var(--accent-ring)',
                color: 'var(--accent)',
              }}
            >
              <Palette className="h-3.5 w-3.5" />
              <span>64 Feature Parity Matrix · Zero Restart Customization</span>
            </span>
            <h1 className="mt-5 font-display text-3xl font-medium sm:text-5xl" style={{ color: 'var(--ink)' }}>
              {lang === 'id'
                ? 'Tema, layout, keyboard virtual, dan viewer bawaan.'
                : 'Themes, layouts, virtual keyboard, and built-in viewers.'}
            </h1>
            <p className="mt-4 text-base leading-relaxed sm:text-lg" style={{ color: 'var(--ink-2)' }}>
              {lang === 'id'
                ? 'Dirancang dengan paritas fitur penuh terhadap eDEX-UI, diperkeras tanpa XSS maupun injeksi shell, dengan font SIL OFL-1.1 dan audio SFX opsional.'
                : 'Engineered for comprehensive feature parity with eDEX-UI, hardened against XSS and shell injection, using SIL OFL-1.1 fonts and optional native audio SFX.'}
            </p>
          </div>

          {/* Interactive Live Theme Bar */}
          <div className="zerta-card mt-10 rounded-2xl p-6">
            <div className="flex flex-wrap items-center justify-between gap-4">
              <div>
                <h2 className="font-display text-lg font-medium" style={{ color: 'var(--ink)' }}>
                  {lang === 'id' ? '21 Tema Bawaan (Coba Switch Live)' : '21 Built-In Themes (Try Live Switching)'}
                </h2>
                <p className="mt-1 text-xs" style={{ color: 'var(--muted)' }}>
                  {lang === 'id'
                    ? 'Klik 5 tema utama di samping untuk langsung mengubah aksen situs ini, atau pakai Ctrl+Shift+T di dalam aplikasi.'
                    : 'Click the 5 flagship themes to switch this site accent live, or press Ctrl+Shift+T inside ZERTA.'}
                </p>
              </div>
              <div className="flex flex-wrap gap-2">
                {ZERTA_THEMES.map((t) => {
                  const active = theme === t.id
                  return (
                    <button
                      key={t.id}
                      type="button"
                      onClick={() => setTheme(t.id)}
                      className="inline-flex items-center gap-2 rounded-lg border px-3 py-1.5 font-mono text-xs transition-colors cursor-pointer"
                      style={{
                        backgroundColor: active ? 'var(--subtle)' : 'var(--code-bg)',
                        borderColor: active ? t.hex : 'var(--border)',
                        color: active ? 'var(--ink)' : 'var(--ink-2)',
                      }}
                    >
                      <span className="h-2.5 w-2.5 rounded-full" style={{ backgroundColor: t.hex }} />
                      <span>{t.label}</span>
                    </button>
                  )
                })}
              </div>
            </div>

            <div className="mt-5 flex flex-wrap gap-2 border-t pt-5" style={{ borderColor: 'var(--border)' }}>
              {BUILTIN_THEMES_21.map((name) => (
                <span
                  key={name}
                  className="rounded-md border px-2.5 py-1 font-mono text-[11px]"
                  style={{
                    backgroundColor: 'var(--code-bg)',
                    borderColor: 'var(--border)',
                    color: name === theme ? 'var(--accent)' : 'var(--ink-2)',
                  }}
                >
                  {name}.toml
                </span>
              ))}
            </div>
          </div>
        </div>
      </section>

      {/* 6 Layout Presets */}
      <section className="border-b" style={{ borderColor: 'var(--border)' }}>
        <div className="mx-auto max-w-7xl px-6 py-16 sm:px-10 lg:px-12">
          <RevealInView>
            <div className="inline-flex items-center gap-1.5 font-mono text-xs uppercase tracking-[0.14em]" style={{ color: 'var(--accent)' }}>
              <LayoutGrid className="h-3.5 w-3.5" />
              <span>6 Declarative Layout Presets</span>
            </div>
            <h2 className="mt-2 font-display text-2xl font-medium sm:text-3xl" style={{ color: 'var(--ink)' }}>
              {lang === 'id'
                ? 'Responsif di 16:9, 16:10, 21:9, dan 4:3 tanpa injectCSS.'
                : 'Responsive across 16:9, 16:10, 21:9, and 4:3 without unsafe injectCSS.'}
            </h2>
          </RevealInView>

          <StaggerGrid className="mt-8 grid gap-4 sm:grid-cols-2 lg:grid-cols-3">
            {LAYOUT_PRESETS.map((preset) => (
              <StaggerItem key={preset.name}>
                <div className="zerta-card h-full rounded-xl p-5">
                  <div className="font-mono text-sm font-semibold" style={{ color: 'var(--accent)' }}>
                    LayoutPreset::{preset.name}
                  </div>
                  <p className="mt-2 text-sm leading-relaxed" style={{ color: 'var(--ink-2)' }}>
                    {pick(preset.desc, lang)}
                  </p>
                </div>
              </StaggerItem>
            ))}
          </StaggerGrid>
        </div>
      </section>

      {/* Keyboard + Viewers + Audio */}
      <section className="border-b" style={{ borderColor: 'var(--border)' }}>
        <div className="mx-auto max-w-7xl px-6 py-16 sm:px-10 lg:px-12">
          <div className="grid gap-6 lg:grid-cols-2">
            {/* Virtual Keyboard */}
            <RevealInView className="zerta-card rounded-2xl p-6">
              <div className="flex items-center gap-2.5">
                <Keyboard className="h-4 w-4" style={{ color: 'var(--accent)' }} />
                <h2 className="font-display text-xl font-medium" style={{ color: 'var(--ink)' }}>
                  {lang === 'id' ? '19 Layout Keyboard & 13 Dead-Key' : '19 Keyboard Layouts & 13 Dead Keys'}
                </h2>
              </div>
              <p className="mt-2 text-sm leading-relaxed" style={{ color: 'var(--ink-2)' }}>
                {lang === 'id'
                  ? 'Termasuk layout en-WORKMAN yang sudah diperbaiki, bug stuck-cedilla yang diperbaiki, mirroring keyboard fisik, hold-repeat 400ms/70ms, dan Password Mode (Ctrl+Shift+P).'
                  : 'Includes repaired en-WORKMAN, single-use cedilla fix, live physical key mirroring, 400ms/70ms hold-repeat, and Password Mode (Ctrl+Shift+P).'}
              </p>

              <div className="mt-4 flex flex-wrap gap-1.5">
                {KEYBOARD_LAYOUTS_19.map((kb) => (
                  <span
                    key={kb}
                    className="rounded border px-2 py-0.5 font-mono text-[11px]"
                    style={{ backgroundColor: 'var(--code-bg)', borderColor: 'var(--border)', color: 'var(--ink-2)' }}
                  >
                    {kb}
                  </span>
                ))}
              </div>

              <div className="mt-4 border-t pt-4" style={{ borderColor: 'var(--border)' }}>
                <div className="mb-2 font-mono text-[10.5px] uppercase tracking-wider" style={{ color: 'var(--muted)' }}>
                  13 Dead-Key Diacritics + Greek
                </div>
                <div className="flex flex-wrap gap-1.5">
                  {DEAD_KEY_MODES_13.map((dk) => (
                    <span
                      key={dk}
                      className="rounded px-2 py-0.5 font-mono text-[10.5px]"
                      style={{ backgroundColor: 'var(--accent-soft)', color: 'var(--accent)' }}
                    >
                      {dk}
                    </span>
                  ))}
                </div>
              </div>
            </RevealInView>

            {/* Safe Viewers & Audio SFX */}
            <RevealInView delay={0.08} className="flex flex-col gap-6">
              <div className="zerta-card rounded-2xl p-6">
                <div className="flex items-center gap-2.5">
                  <FileCode2 className="h-4 w-4" style={{ color: 'var(--accent)' }} />
                  <h2 className="font-display text-xl font-medium" style={{ color: 'var(--ink)' }}>
                    {lang === 'id' ? 'Viewer Bawaan yang Aman' : 'Built-In Safe Viewers'}
                  </h2>
                </div>
                <ul className="mt-3 space-y-2 text-sm" style={{ color: 'var(--ink-2)' }}>
                  <li>
                    <strong style={{ color: 'var(--ink)' }}>Text Editor:</strong>{' '}
                    {lang === 'id' ? 'UTF-8 hingga 10 MiB, deteksi biner, simpan atomik.' : 'UTF-8 up to 10 MiB, binary guard, atomic disk saves.'}
                  </li>
                  <li>
                    <strong style={{ color: 'var(--ink)' }}>Image &amp; SVG:</strong>{' '}
                    PNG, JPEG, GIF, WebP, BMP, ICO + SVG rasterization (`resvg`).
                  </li>
                  <li>
                    <strong style={{ color: 'var(--ink)' }}>PDF Reader:</strong>{' '}
                    {lang === 'id' ? 'Pure-Rust hayro (zoom 50%–200%, navigasi halaman).' : 'Pure-Rust hayro engine (50%–200% zoom, page nav).'}
                  </li>
                  <li>
                    <strong style={{ color: 'var(--ink)' }}>Media &amp; External:</strong>{' '}
                    {lang === 'id'
                      ? 'Audio native (--features audio); video preview + xdg-open aman (memblokir executable & .desktop).'
                      : 'Native audio (--features audio); video metadata preview + safe xdg-open (blocks executables & .desktop).'}
                  </li>
                </ul>
              </div>

              <div className="zerta-card rounded-2xl p-6">
                <div className="flex items-center gap-2.5">
                  <Volume2 className="h-4 w-4" style={{ color: 'var(--accent)' }} />
                  <h2 className="font-display text-xl font-medium" style={{ color: 'var(--ink)' }}>
                    {lang === 'id' ? '13 Audio SFX Bawaan (--features audio)' : '13 Embedded WAV SFX (--features audio)'}
                  </h2>
                </div>
                <p className="mt-2 text-sm leading-relaxed" style={{ color: 'var(--ink-2)' }}>
                  {lang === 'id'
                    ? 'Cue alarm, denied, error, expand, folder, granted, info, keyboard, panels, scan, stdin, stdout, dan theme (GPL-3.0) diputar via rodio + ALSA, lengkap dengan kontrol volume & suppress otomatis di Password Mode.'
                    : 'alarm, denied, error, expand, folder, granted, info, keyboard, panels, scan, stdin, stdout, and theme cues (GPL-3.0) powered by rodio + ALSA with volume controls and automatic Password Mode muting.'}
                </p>
              </div>
            </RevealInView>
          </div>
        </div>
      </section>

      {/* Shortcuts Table */}
      <section className="mx-auto max-w-7xl px-6 py-16 sm:px-10 lg:px-12">
        <RevealInView>
          <div className="inline-flex items-center gap-1.5 font-mono text-xs uppercase tracking-[0.14em]" style={{ color: 'var(--accent)' }}>
            <Command className="h-3.5 w-3.5" />
            <span>shortcuts.toml</span>
          </div>
          <h2 className="mt-2 font-display text-2xl font-medium sm:text-3xl" style={{ color: 'var(--ink)' }}>
            {lang === 'id' ? 'Pintasan Keyboard Default' : 'Default Interactive Shortcuts'}
          </h2>

          <div className="mt-6 overflow-x-auto rounded-xl border" style={{ borderColor: 'var(--border)' }}>
            <table className="w-full text-left text-sm">
              <thead style={{ backgroundColor: 'var(--surface)' }}>
                <tr className="border-b font-mono text-xs" style={{ borderColor: 'var(--border)', color: 'var(--muted)' }}>
                  <th className="px-4 py-3">{lang === 'id' ? 'Tombol' : 'Shortcut'}</th>
                  <th className="px-4 py-3">{lang === 'id' ? 'Aksi' : 'Action'}</th>
                  <th className="px-4 py-3">{lang === 'id' ? 'Fungsi' : 'Description'}</th>
                </tr>
              </thead>
              <tbody className="divide-y" style={{ borderColor: 'var(--border)' }}>
                {SHORTCUTS_14.map((s) => (
                  <tr key={s.action} style={{ backgroundColor: 'var(--bg)' }}>
                    <td className="whitespace-nowrap px-4 py-3 font-mono text-xs" style={{ color: 'var(--accent)' }}>
                      {s.keys}
                    </td>
                    <td className="whitespace-nowrap px-4 py-3 font-mono text-xs" style={{ color: 'var(--ink)' }}>
                      {s.action}
                    </td>
                    <td className="px-4 py-3 text-xs sm:text-sm" style={{ color: 'var(--ink-2)' }}>
                      {pick(s.desc, lang)}
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        </RevealInView>
      </section>
    </div>
  )
}
