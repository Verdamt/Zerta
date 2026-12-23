import { Command, FileCode2, LayoutGrid, Palette, Shield, Volume2 } from 'lucide-react'
import { RevealInView, StaggerGrid, StaggerItem } from '../components/MotionPrimitives'
import { useApp, ZERTA_THEMES } from '../context/AppContext'
import {
  BUILTIN_THEMES_5,
  INSPECTOR_TABS,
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
              <span>VERDAMT Obsidian · Zero-Restart Customization</span>
            </span>
            <h1 className="mt-5 font-display text-3xl font-medium sm:text-5xl" style={{ color: 'var(--ink)' }}>
              {lang === 'id'
                ? 'Tema terkurasi, Inspector Rail, Command Palette, dan viewer aman.'
                : 'Curated themes, Inspector Rail, Command Palette, and safe viewers.'}
            </h1>
            <p className="mt-4 text-base leading-relaxed sm:text-lg" style={{ color: 'var(--ink-2)' }}>
              {lang === 'id'
                ? 'Dirancang sebagai kokpit terminal keamanan native Linux dengan identitas visual VERDAMT Obsidian, shortcut aman-terminal, font SIL OFL-1.1, dan audio SFX opsional.'
                : 'Engineered as a Linux-native security cockpit terminal with the VERDAMT Obsidian visual language, terminal-safe shortcuts, SIL OFL-1.1 fonts, and optional native audio SFX.'}
            </p>
          </div>

          {/* Interactive Live Theme Bar */}
          <div className="zerta-card mt-10 rounded-2xl p-6">
            <div className="flex flex-wrap items-center justify-between gap-4">
              <div>
                <h2 className="font-display text-lg font-medium" style={{ color: 'var(--ink)' }}>
                  {lang === 'id' ? '5 Tema Terkurasi (Coba Switch Live)' : '5 Curated Themes (Try Live Switching)'}
                </h2>
                <p className="mt-1 text-xs" style={{ color: 'var(--muted)' }}>
                  {lang === 'id'
                    ? 'Klik tema di samping untuk langsung mengganti aksen halaman ini, atau tekan Ctrl+Shift+P / Ctrl+Shift+T di dalam ZERTA.'
                    : 'Click any curated theme to switch this site accent live, or press Ctrl+Shift+P / Ctrl+Shift+T inside ZERTA.'}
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
              {BUILTIN_THEMES_5.map((name) => (
                <span
                  key={name}
                  className="rounded-md border px-2.5 py-1 font-mono text-[11px]"
                  style={{
                    backgroundColor: 'var(--code-bg)',
                    borderColor: name === theme ? 'var(--accent-ring)' : 'var(--border)',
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

      {/* 2 Declarative Workspace Layouts */}
      <section className="border-b" style={{ borderColor: 'var(--border)' }}>
        <div className="mx-auto max-w-7xl px-6 py-16 sm:px-10 lg:px-12">
          <RevealInView>
            <div className="inline-flex items-center gap-1.5 font-mono text-xs uppercase tracking-[0.14em]" style={{ color: 'var(--accent)' }}>
              <LayoutGrid className="h-3.5 w-3.5" />
              <span>2 Declarative Workspace Modes</span>
            </div>
            <h2 className="mt-2 font-display text-2xl font-medium sm:text-3xl" style={{ color: 'var(--ink)' }}>
              {lang === 'id'
                ? 'Zerta Command & Zen — lega, presisi, dan responsif di 16:9, 16:10, 21:9, & 4:3.'
                : 'Zerta Command & Zen — spacious, precise, and responsive across 16:9, 16:10, 21:9, & 4:3.'}
            </h2>
          </RevealInView>

          <StaggerGrid className="mt-8 grid gap-4 md:grid-cols-2">
            {LAYOUT_PRESETS.map((preset) => (
              <StaggerItem key={preset.name}>
                <div className="zerta-card h-full rounded-xl p-6">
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

      {/* Inspector Rail + Safe Viewers + Audio */}
      <section className="border-b" style={{ borderColor: 'var(--border)' }}>
        <div className="mx-auto max-w-7xl px-6 py-16 sm:px-10 lg:px-12">
          <div className="grid gap-6 lg:grid-cols-2">
            {/* Collapsible Inspector Rail */}
            <RevealInView className="zerta-card rounded-2xl p-6">
              <div className="flex items-center gap-2.5">
                <Shield className="h-4 w-4" style={{ color: 'var(--accent)' }} />
                <h2 className="font-display text-xl font-medium" style={{ color: 'var(--ink)' }}>
                  {lang === 'id' ? 'Inspector Rail Lipat (4 Tab)' : 'Collapsible Inspector Rail (4 Tabs)'}
                </h2>
              </div>
              <p className="mt-2 text-sm leading-relaxed" style={{ color: 'var(--ink-2)' }}>
                {lang === 'id'
                  ? 'Buka/tutup instan lewat Ctrl+Shift+B tanpa mengganggu sesi PTY. Globe 3D WGSL otomatis berhenti merender GPU saat tab GLOBE tidak aktif.'
                  : 'Toggle instantaneously with Ctrl+Shift+B without interrupting PTY sessions. The 3D WGSL Globe pauses GPU redraws automatically whenever the GLOBE tab is inactive.'}
              </p>

              <div className="mt-4 space-y-3">
                {INSPECTOR_TABS.map((t) => (
                  <div
                    key={t.name}
                    className="rounded-lg border p-3"
                    style={{ backgroundColor: 'var(--code-bg)', borderColor: 'var(--border)' }}
                  >
                    <div className="flex items-center gap-2">
                      <span
                        className="rounded px-1.5 py-0.5 font-mono text-[10.5px] font-semibold"
                        style={{ backgroundColor: 'var(--accent-soft)', color: 'var(--accent)' }}
                      >
                        {t.name}
                      </span>
                      <span className="text-xs font-semibold" style={{ color: 'var(--ink)' }}>
                        {pick(t.title, lang)}
                      </span>
                    </div>
                    <p className="mt-1.5 text-xs leading-relaxed" style={{ color: 'var(--ink-2)' }}>
                      {pick(t.desc, lang)}
                    </p>
                  </div>
                ))}
              </div>
            </RevealInView>

            {/* Safe Viewers & Audio SFX */}
            <RevealInView delay={0.08} className="flex flex-col gap-6">
              <div className="zerta-card rounded-2xl p-6">
                <div className="flex items-center gap-2.5">
                  <FileCode2 className="h-4 w-4" style={{ color: 'var(--accent)' }} />
                  <h2 className="font-display text-xl font-medium" style={{ color: 'var(--ink)' }}>
                    {lang === 'id' ? 'Viewer Bawaan yang Diperkeras' : 'Hardened Built-In Viewers'}
                  </h2>
                </div>
                <ul className="mt-3 space-y-2 text-sm" style={{ color: 'var(--ink-2)' }}>
                  <li>
                    <strong style={{ color: 'var(--ink)' }}>Text Editor:</strong>{' '}
                    {lang === 'id'
                      ? 'UTF-8 hingga 10 MiB, deteksi biner, simpan atomik menjaga izin 0600/0755.'
                      : 'UTF-8 up to 10 MiB, binary guard, atomic saves preserving exact 0600/0755 permissions.'}
                  </li>
                  <li>
                    <strong style={{ color: 'var(--ink)' }}>Image &amp; SVG:</strong>{' '}
                    {lang === 'id'
                      ? 'PNG/JPEG/GIF/WebP/BMP/ICO berbatas memori 64 MiB (anti-decompression bomb) + SVG (blokir DTD/ENTITY).'
                      : 'PNG/JPEG/GIF/WebP/BMP/ICO with pre-decode 64 MiB limits (anti-bomb) + SVG (blocks DTD/ENTITY).'}
                  </li>
                  <li>
                    <strong style={{ color: 'var(--ink)' }}>PDF Reader:</strong>{' '}
                    {lang === 'id'
                      ? 'Pure-Rust hayro (maks 2.000 halaman, pixmap dibatasi 4096×4096 px).'
                      : 'Pure-Rust hayro engine (2,000-page cap, 4096×4096 px pixmap cap).'}
                  </li>
                  <li>
                    <strong style={{ color: 'var(--ink)' }}>Media &amp; External:</strong>{' '}
                    {lang === 'id'
                      ? 'Audio native (--features audio); video preview + xdg-open aman (blokir executable & .desktop).'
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
                    ? 'Cue alarm, denied, error, expand, folder, granted, info, keyboard, panels, scan, stdin, stdout, dan theme (GPL-3.0) diputar via rodio + ALSA, lengkap dengan kontrol volume & Password Audio Mask Mode (Ctrl+Shift+M).'
                    : 'alarm, denied, error, expand, folder, granted, info, keyboard, panels, scan, stdin, stdout, and theme cues (GPL-3.0) powered by rodio + ALSA with volume controls and Password Audio Mask Mode (Ctrl+Shift+M).'}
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
            {lang === 'id' ? 'Pintasan Keyboard Default (Aman-Terminal)' : 'Default Terminal-Safe Shortcuts'}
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
