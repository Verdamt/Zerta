import { useMemo, useState } from 'react'
import { CheckCircle2, Lock, Search, ShieldAlert, ShieldCheck } from 'lucide-react'
import { RevealInView, StaggerGrid, StaggerItem } from '../components/MotionPrimitives'
import { InlineCodeText, SectionHeader } from '../components/SiliconPrimitives'
import { useApp } from '../context/AppContext'
import { SECURITY_MITIGATIONS, WORKSPACE_CRATES } from '../data/architecture'
import { pick } from '../i18n/translations'

type SevFilter = 'ALL' | 'Critical' | 'High' | 'Medium' | 'Low'

export function SecuritySection() {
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
    if (s === 'Medium') return { bg: 'var(--accent-soft)', color: 'var(--accent-bright)' }
    return { bg: 'var(--subtle)', color: 'var(--ink-2)' }
  }

  return (
    <section id="security" className="relative z-10 py-14 sm:py-18">
      <div className="mx-auto max-w-7xl px-5 sm:px-8 lg:px-12">
        <RevealInView>
          <SectionHeader
            bus="02"
            eyebrow={lang === 'id' ? 'Arsitektur 9 Crate & Keamanan' : '9-Crate Architecture & Security'}
            title={
              lang === 'id'
                ? 'Arsitektur modular 9 crate dengan #![forbid(unsafe_code)].'
                : '9-crate modular silicon with #![forbid(unsafe_code)].'
            }
            subtitle={
              lang === 'id'
                ? 'Setiap subsistem diisolasi dalam crate Rust yang dapat diuji secara headless, lolos cargo audit & cargo deny (0 advisories), serta di-fuzz 1 juta iterasi pada parser ANSI di CI.'
                : 'Every subsystem is isolated into a headlessly testable Rust crate, gated by cargo audit & cargo deny (0 advisories), and stress-tested with 1M-iteration CI ANSI fuzzing.'
            }
          />
        </RevealInView>

        {/* 9-Crate Silicon Die Package Grid (3x3 on desktop) */}
        <StaggerGrid className="mt-10 grid gap-4 md:grid-cols-2 lg:grid-cols-3">
          {WORKSPACE_CRATES.map((crate) => (
            <StaggerItem key={crate.pkg}>
              <div className="ic-card flex h-full flex-col justify-between rounded-xl p-5">
                <div>
                  <div className="flex items-center justify-between gap-2">
                    <span className="font-mono text-sm font-semibold" style={{ color: 'var(--ink)' }}>
                      {crate.pkg}
                    </span>
                    <span
                      className="rounded border px-1.5 py-0.5 font-mono text-[10px]"
                      style={{
                        backgroundColor: 'var(--code-bg)',
                        borderColor: 'var(--border)',
                        color: 'var(--accent)',
                      }}
                    >
                      {crate.code}
                    </span>
                  </div>
                  <div className="mt-0.5 font-mono text-[10.5px]" style={{ color: 'var(--muted)' }}>
                    {crate.dir}
                  </div>
                  <p className="mt-2.5 text-xs leading-relaxed sm:text-[13px]" style={{ color: 'var(--ink-2)' }}>
                    <InlineCodeText text={pick(crate.role, lang)} />
                  </p>
                </div>

                <div className="mt-4 flex flex-wrap gap-1.5">
                  {crate.highlights.map((h) => (
                    <span
                      key={h}
                      className="rounded border px-2 py-0.5 font-mono text-[10px]"
                      style={{
                        backgroundColor: 'var(--code-bg)',
                        borderColor: 'var(--border)',
                        color: 'var(--accent-bright)',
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

        {/* Strict Offline-First Privacy Policy Plate */}
        <RevealInView className="mt-8">
          <div className="ic-card rounded-2xl p-6 sm:p-7">
            <div className="flex flex-wrap items-center justify-between gap-3">
              <div className="flex items-center gap-2.5">
                <Lock className="h-4 w-4" style={{ color: 'var(--ok)' }} />
                <h3 className="font-display text-lg font-medium" style={{ color: 'var(--ink)' }}>
                  {lang === 'id'
                    ? 'Kebijakan Privasi Strict Offline-First (0 Port Jaringan)'
                    : 'Strict Offline-First Privacy Defaults (0 Listening Net Ports)'}
                </h3>
              </div>
              <span className="font-mono text-[11px]" style={{ color: 'var(--ok)' }}>
                zerta --print-privacy-report
              </span>
            </div>

            <p className="mt-2 max-w-3xl text-sm leading-relaxed" style={{ color: 'var(--ink-2)' }}>
              {lang === 'id'
                ? 'ZERTA tidak membuka port TCP/UDP listening dan tidak mengirim paket keluar secara default. Redaksi secret pada log dan panic hook bersifat best-effort dan terdokumentasi jujur di SECURITY.md.'
                : 'ZERTA opens zero listening TCP/UDP network ports and sends zero outbound packets by default. Log and panic secret redaction is explicitly framed as best-effort and documented in SECURITY.md.'}
            </p>

            <div className="mt-5 grid gap-3 sm:grid-cols-2 lg:grid-cols-4">
              {[
                { k: 'allow_ping_probe', v: 'false', note: 'Opt-in TCP 1.1.1.1:80' },
                { k: 'allow_external_ip_lookup', v: 'false', note: 'Opt-in cached-root rustls' },
                { k: 'allow_update_check', v: 'false', note: 'Zero boot-time GitHub ping' },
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

        {/* Interactive Security Audit & Hardening Matrix */}
        <RevealInView className="mt-10">
          <div className="flex flex-col justify-between gap-4 md:flex-row md:items-end">
            <div>
              <div
                className="inline-flex items-center gap-1.5 font-mono text-[11px] uppercase tracking-[0.16em]"
                style={{ color: 'var(--accent)' }}
              >
                <ShieldAlert className="h-3.5 w-3.5" />
                <span>SEC-REF-01 .. SEC-REF-08 · v0.1.4–v0.1.11 HARDENING</span>
              </div>
              <h3 className="mt-1.5 font-display text-xl font-medium sm:text-2xl" style={{ color: 'var(--ink)' }}>
                {lang === 'id' ? 'Matriks Mitigasi & Audit Keamanan' : 'Security Audit & Mitigation Matrix'}
              </h3>
            </div>

            <div className="flex flex-wrap items-center gap-2">
              <div
                className="flex items-center gap-2 rounded-lg border px-3 py-1.5"
                style={{ backgroundColor: 'var(--surface-glass)', borderColor: 'var(--border)' }}
              >
                <Search className="h-3.5 w-3.5" style={{ color: 'var(--muted)' }} />
                <input
                  type="text"
                  value={query}
                  onChange={(e) => setQuery(e.target.value)}
                  placeholder={lang === 'id' ? 'Cari mitigasi...' : 'Filter mitigations...'}
                  className="w-36 bg-transparent text-xs outline-none sm:w-44"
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
                    className="rounded-lg border px-2.5 py-1.5 font-mono text-[11px] transition-colors cursor-pointer"
                    style={{
                      backgroundColor: active ? 'var(--accent-soft)' : 'var(--surface-glass)',
                      borderColor: active ? 'var(--accent-ring)' : 'var(--border)',
                      color: active ? 'var(--accent-bright)' : 'var(--muted)',
                    }}
                  >
                    {level}
                  </button>
                )
              })}
            </div>
          </div>

          <div className="mt-5 grid gap-3.5 md:grid-cols-2">
            {filtered.map((item) => {
              const tone = sevTone(item.severity)
              return (
                <div key={item.id} className="ic-card flex flex-col justify-between rounded-xl p-5">
                  <div>
                    <div className="flex flex-wrap items-center justify-between gap-2">
                      <div className="flex items-center gap-2">
                        <span className="font-mono text-xs font-semibold" style={{ color: 'var(--ink)' }}>
                          {item.id}
                        </span>
                        <span
                          className="rounded-full px-2.5 py-0.5 font-mono text-[10px] font-semibold"
                          style={{ backgroundColor: tone.bg, color: tone.color }}
                        >
                          {item.severity}
                        </span>
                      </div>
                      <span
                        className="inline-flex items-center gap-1 font-mono text-[10.5px]"
                        style={{ color: 'var(--ok)' }}
                      >
                        <CheckCircle2 className="h-3.5 w-3.5" />
                        <span>{item.verifiedBy}</span>
                      </span>
                    </div>

                    <div className="mt-3 space-y-2.5 text-xs leading-relaxed">
                      <div>
                        <span className="font-mono text-[10px] uppercase tracking-wider" style={{ color: 'var(--muted)' }}>
                          {lang === 'id' ? 'Risiko Referensi: ' : 'Legacy Issue: '}
                        </span>
                        <span style={{ color: 'var(--ink-2)' }}>
                          <InlineCodeText text={pick(item.legacyIssue, lang)} />
                        </span>
                      </div>
                      <div
                        className="rounded-lg border p-2.5"
                        style={{ backgroundColor: 'var(--code-bg)', borderColor: 'var(--border)' }}
                      >
                        <div
                          className="mb-1 inline-flex items-center gap-1 font-mono text-[10px] uppercase tracking-wider"
                          style={{ color: 'var(--accent)' }}
                        >
                          <ShieldCheck className="h-3 w-3" />
                          <span>{lang === 'id' ? 'Kontrol Native ZERTA' : 'ZERTA Native Control'}</span>
                        </div>
                        <p style={{ color: 'var(--ink)' }}>
                          <InlineCodeText text={pick(item.zertaControl, lang)} />
                        </p>
                      </div>
                    </div>
                  </div>
                </div>
              )
            })}
          </div>
        </RevealInView>
      </div>
    </section>
  )
}
