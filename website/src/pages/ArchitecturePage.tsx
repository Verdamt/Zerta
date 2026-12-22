import { useMemo, useState } from 'react'
import { Boxes, CheckCircle2, Lock, Search, ShieldAlert, ShieldCheck } from 'lucide-react'
import { RevealInView, StaggerGrid, StaggerItem } from '../components/MotionPrimitives'
import { useApp } from '../context/AppContext'
import { SECURITY_MITIGATIONS, WORKSPACE_CRATES } from '../data/architecture'
import { pick } from '../i18n/translations'

type SevFilter = 'ALL' | 'Critical' | 'High' | 'Medium' | 'Low'

export function ArchitecturePage() {
  const { lang } = useApp()
  const [query, setQuery] = useState('')
  const [sev, setSev] = useState<SevFilter>('ALL')

  const filtered = useMemo(() => {
    const q = query.trim().toLowerCase()
    return SECURITY_MITIGATIONS.filter((item) => {
      const matchSev = sev === 'ALL' || item.severity === sev
      const matchQ =
        !q ||
        item.id.toLowerCase().includes(q) ||
        item.legacyIssue.en.toLowerCase().includes(q) ||
        item.legacyIssue.id.toLowerCase().includes(q) ||
        item.zertaControl.en.toLowerCase().includes(q) ||
        item.zertaControl.id.toLowerCase().includes(q) ||
        item.verifiedBy.toLowerCase().includes(q)
      return matchSev && matchQ
    })
  }, [query, sev])

  const sevTone = (s: string) => {
    if (s === 'Critical') return { bg: 'var(--danger-soft)', color: 'var(--danger)' }
    if (s === 'High') return { bg: 'var(--warn-soft)', color: 'var(--warn)' }
    if (s === 'Medium') return { bg: 'var(--accent-soft)', color: 'var(--accent)' }
    return { bg: 'var(--subtle)', color: 'var(--ink-2)' }
  }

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
              <Boxes className="h-3.5 w-3.5" />
              <span>10-Crate Rust Workspace · #![forbid(unsafe_code)]</span>
            </span>

            <h1 className="mt-5 font-display text-3xl font-medium sm:text-5xl" style={{ color: 'var(--ink)' }}>
              {lang === 'id'
                ? 'Arsitektur modular & keamanan defense-in-depth.'
                : 'Modular workspace & defense-in-depth security.'}
            </h1>
            <p className="mt-4 text-base leading-relaxed sm:text-lg" style={{ color: 'var(--ink-2)' }}>
              {lang === 'id'
                ? 'Setiap komponen ZERTA dipisah ke dalam crate yang dapat diuji secara headless tanpa display server, diaudit dengan cargo-audit & cargo-deny, dan diverifikasi terhadap 10 kelemahan keamanan referensi eDEX-UI v2.2.8.'
                : 'Every ZERTA subsystem is isolated into a headlessly testable Rust crate, audited with cargo-audit and cargo-deny, and verified against all 10 security weaknesses identified in eDEX-UI v2.2.8.'}
            </p>
          </div>

          {/* 10 Workspace Crates */}
          <StaggerGrid className="mt-10 grid gap-4 md:grid-cols-2">
            {WORKSPACE_CRATES.map((crate) => (
              <StaggerItem key={crate.pkg}>
                <div className="zerta-card flex h-full flex-col justify-between rounded-xl p-5">
                  <div>
                    <div className="flex flex-wrap items-center justify-between gap-2">
                      <span className="font-mono text-sm font-semibold" style={{ color: 'var(--ink)' }}>
                        {crate.pkg}
                      </span>
                      <span className="font-mono text-[11px]" style={{ color: 'var(--muted)' }}>
                        {crate.dir}
                      </span>
                    </div>
                    <p className="mt-2.5 text-sm leading-relaxed" style={{ color: 'var(--ink-2)' }}>
                      {pick(crate.role, lang)}
                    </p>
                  </div>

                  <div className="mt-4 flex flex-wrap gap-1.5">
                    {crate.highlights.map((h) => (
                      <span
                        key={h}
                        className="rounded-md border px-2 py-0.5 font-mono text-[10.5px]"
                        style={{
                          backgroundColor: 'var(--code-bg)',
                          borderColor: 'var(--border)',
                          color: 'var(--accent)',
                        }}
                      >
                        {h}
                      </span>
                    ))}
                  </div>
                </div>
              </StaggerItem>
            ))}
          </StaggerGrid>
        </div>
      </section>

      {/* Offline-First Privacy Policy */}
      <section className="border-b" style={{ borderColor: 'var(--border)' }}>
        <div className="mx-auto max-w-7xl px-6 py-14 sm:px-10 lg:px-12">
          <RevealInView>
            <div className="zerta-card rounded-2xl p-6 sm:p-8">
              <div className="flex items-center gap-2.5">
                <Lock className="h-4 w-4" style={{ color: 'var(--ok)' }} />
                <h2 className="font-display text-xl font-medium" style={{ color: 'var(--ink)' }}>
                  {lang === 'id' ? 'Kebijakan Privasi Strict Offline-First' : 'Strict Offline-First Privacy Defaults'}
                </h2>
              </div>
              <p className="mt-2.5 max-w-3xl text-sm leading-relaxed" style={{ color: 'var(--ink-2)' }}>
                {lang === 'id'
                  ? 'Secara default, ZERTA tidak pernah mengirim satu paket pun ke internet dan tidak mengunduh database GeoIP otomatis. Semua kapabilitas jaringan bersifat opt-in eksplisit dan transparan lewat Ctrl+Shift+S atau zerta --print-privacy-report.'
                  : 'By default, ZERTA sends zero outbound packets and never auto-downloads GeoIP databases. Every external probe is strictly opt-in and inspectable via Ctrl+Shift+S or zerta --print-privacy-report.'}
              </p>

              <div className="mt-6 grid gap-3 sm:grid-cols-2 lg:grid-cols-4">
                {[
                  { k: 'allow_ping_probe', v: 'false', note: 'TCP connect 1.1.1.1:80' },
                  { k: 'allow_external_ip_lookup', v: 'false', note: 'HTTPS rustls lookup' },
                  { k: 'allow_update_check', v: 'false', note: 'No startup GitHub ping' },
                  { k: 'geoip_db_path', v: 'None', note: 'Local user .mmdb only' },
                ].map((row) => (
                  <div
                    key={row.k}
                    className="rounded-lg border p-3.5 font-mono text-xs"
                    style={{ backgroundColor: 'var(--code-bg)', borderColor: 'var(--border)' }}
                  >
                    <div style={{ color: 'var(--ink-2)' }}>{row.k}</div>
                    <div className="mt-1 font-semibold" style={{ color: 'var(--ok)' }}>
                      = {row.v}
                    </div>
                    <div className="mt-1 text-[10.5px]" style={{ color: 'var(--muted)' }}>
                      {row.note}
                    </div>
                  </div>
                ))}
              </div>
            </div>
          </RevealInView>
        </div>
      </section>

      {/* Interactive Security Audit Matrix (SEC-REF-01..10) */}
      <section className="mx-auto max-w-7xl px-6 py-16 sm:px-10 lg:px-12">
        <RevealInView>
          <div className="flex flex-col justify-between gap-4 md:flex-row md:items-end">
            <div>
              <div className="inline-flex items-center gap-1.5 font-mono text-xs uppercase tracking-[0.14em]" style={{ color: 'var(--accent)' }}>
                <ShieldAlert className="h-3.5 w-3.5" />
                <span>SEC-REF-01 .. SEC-REF-10</span>
              </div>
              <h2 className="mt-2 font-display text-2xl font-medium sm:text-3xl" style={{ color: 'var(--ink)' }}>
                {lang === 'id'
                  ? 'Matriks Audit & Mitigasi Keamanan'
                  : 'Security Audit & Mitigation Matrix'}
              </h2>
              <p className="mt-2 text-sm" style={{ color: 'var(--ink-2)' }}>
                {lang === 'id'
                  ? 'Semua 10 temuan audit kode referensi eDEX-UI v2.2.8 telah dimitigasi & diverifikasi lewat test otomatis.'
                  : 'All 10 findings from the eDEX-UI v2.2.8 reference audit are mitigated and regression-tested.'}
              </p>
            </div>

            <div className="flex flex-wrap items-center gap-2">
              <div
                className="flex items-center gap-2 rounded-lg border px-3 py-2"
                style={{ backgroundColor: 'var(--surface)', borderColor: 'var(--border)' }}
              >
                <Search className="h-3.5 w-3.5" style={{ color: 'var(--muted)' }} />
                <input
                  type="text"
                  value={query}
                  onChange={(e) => setQuery(e.target.value)}
                  placeholder={lang === 'id' ? 'Cari mitigasi...' : 'Filter mitigations...'}
                  className="w-40 bg-transparent text-xs outline-none sm:w-48"
                  style={{ color: 'var(--ink)' }}
                />
              </div>

              {(['ALL', 'Critical', 'High', 'Medium', 'Low'] as SevFilter[]).map((level) => {
                const active = sev === level
                return (
                  <button
                    key={level}
                    type="button"
                    onClick={() => setSev(level)}
                    className="rounded-lg border px-3 py-2 font-mono text-[11px] transition-colors cursor-pointer"
                    style={{
                      backgroundColor: active ? 'var(--subtle)' : 'var(--surface)',
                      borderColor: active ? 'var(--accent-ring)' : 'var(--border)',
                      color: active ? 'var(--ink)' : 'var(--muted)',
                    }}
                  >
                    {level}
                  </button>
                )
              })}
            </div>
          </div>

          <div className="mt-6 space-y-3">
            {filtered.map((item) => {
              const tone = sevTone(item.severity)
              return (
                <div key={item.id} className="zerta-card rounded-xl p-5">
                  <div className="flex flex-wrap items-center justify-between gap-2">
                    <div className="flex items-center gap-2.5">
                      <span className="font-mono text-xs font-semibold" style={{ color: 'var(--ink)' }}>
                        {item.id}
                      </span>
                      <span
                        className="rounded-full px-2.5 py-0.5 font-mono text-[10.5px] font-semibold"
                        style={{ backgroundColor: tone.bg, color: tone.color }}
                      >
                        {item.severity}
                      </span>
                    </div>
                    <span
                      className="inline-flex items-center gap-1 font-mono text-[11px]"
                      style={{ color: 'var(--ok)' }}
                    >
                      <CheckCircle2 className="h-3.5 w-3.5" />
                      <span>{item.verifiedBy}</span>
                    </span>
                  </div>

                  <div className="mt-3 grid gap-4 md:grid-cols-2">
                    <div>
                      <div className="font-mono text-[10px] uppercase tracking-wider" style={{ color: 'var(--muted)' }}>
                        {lang === 'id' ? 'Kelemahan Referensi (eDEX-UI v2.2.8)' : 'Legacy Reference Issue (eDEX-UI v2.2.8)'}
                      </div>
                      <p className="mt-1 text-sm leading-relaxed" style={{ color: 'var(--ink-2)' }}>
                        {pick(item.legacyIssue, lang)}
                      </p>
                    </div>
                    <div>
                      <div className="inline-flex items-center gap-1 font-mono text-[10px] uppercase tracking-wider" style={{ color: 'var(--accent)' }}>
                        <ShieldCheck className="h-3 w-3" />
                        <span>{lang === 'id' ? 'Kontrol Native ZERTA' : 'ZERTA Native Control'}</span>
                      </div>
                      <p className="mt-1 text-sm leading-relaxed" style={{ color: 'var(--ink)' }}>
                        {pick(item.zertaControl, lang)}
                      </p>
                    </div>
                  </div>
                </div>
              )
            })}
          </div>
        </RevealInView>
      </section>
    </div>
  )
}
