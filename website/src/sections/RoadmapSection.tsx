import { ArrowUpRight, CheckCircle2, Compass, FileText, Shield } from 'lucide-react'
import { RevealInView, StaggerGrid, StaggerItem } from '../components/MotionPrimitives'
import { InlineCodeText, SectionHeader } from '../components/SiliconPrimitives'
import { useApp } from '../context/AppContext'
import { REPO_URL } from '../data/releases'
import { ROADMAP_MILESTONES, type RoadmapMilestone } from '../data/roadmap'
import { pick } from '../i18n/translations'

const BLUEPRINT_DOCS = [
  { label: 'provenance-model.md', href: `${REPO_URL}/blob/main/docs/provenance-model.md` },
  { label: 'policy-format.md', href: `${REPO_URL}/blob/main/docs/policy-format.md` },
  { label: 'attribution.md', href: `${REPO_URL}/blob/main/docs/attribution.md` },
  { label: 'ebpf-architecture-adr.md', href: `${REPO_URL}/blob/main/docs/ebpf-architecture-adr.md` },
  { label: 'migration-0.2.0.md', href: `${REPO_URL}/blob/main/docs/migration-0.2.0.md` },
]

export function RoadmapSection() {
  const { lang } = useApp()

  const stageStyle = (stage: RoadmapMilestone['stage']) => {
    switch (stage) {
      case 'shipped':
        return { bg: 'var(--ok-soft)', border: 'rgba(111, 195, 154, 0.3)', color: 'var(--ok)' }
      case 'next':
        return { bg: 'var(--accent-soft)', border: 'var(--accent-ring)', color: 'var(--accent-bright)' }
      case 'planned':
        return { bg: 'var(--warn-soft)', border: 'rgba(224, 164, 88, 0.3)', color: 'var(--warn)' }
      default:
        return { bg: 'var(--subtle)', border: 'var(--border)', color: 'var(--ink-2)' }
    }
  }

  return (
    <section id="roadmap" className="relative z-10 py-14 sm:py-18">
      <div className="mx-auto max-w-7xl px-5 sm:px-8 lg:px-12">
        <RevealInView>
          <SectionHeader
            bus="04"
            eyebrow={lang === 'id' ? 'Disiplin SemVer & Visi 0.2.x+' : 'SemVer Discipline & 0.2.x+ Horizon'}
            title={
              lang === 'id'
                ? 'Fondasi 0.1.x tuntas. Berikutnya: Causal Provenance & Guardrails Agen AI.'
                : '0.1.x foundation complete. Next: AI-Agent Causal Provenance & Guardrails.'
            }
            subtitle={
              lang === 'id'
                ? 'ZERTA memisahkan stabilitas dari fitur besar secara jujur: semua spesifikasi 0.2.0–0.4.0 sudah diterbitkan sebagai blueprint di docs/, dan implementasinya dimulai bersih di v0.2.0.'
                : 'ZERTA strictly separates stability from expansion: all 0.2.0–0.4.0 specifications are published as open blueprints in docs/, with runtime implementation starting cleanly in v0.2.0.'
            }
          />
        </RevealInView>

        <StaggerGrid className="mt-10 grid gap-5 lg:grid-cols-2">
          {ROADMAP_MILESTONES.map((m) => {
            const st = stageStyle(m.stage)
            return (
              <StaggerItem key={m.version}>
                <div className="ic-card flex h-full flex-col justify-between rounded-2xl p-6">
                  <div>
                    <div className="flex flex-wrap items-center justify-between gap-2">
                      <span
                        className="font-display text-lg font-medium tracking-wide"
                        style={{ color: 'var(--ink)' }}
                      >
                        {m.version}
                      </span>
                      <span
                        className="inline-flex items-center gap-1.5 rounded-full border px-2.5 py-0.5 font-mono text-[10px] font-semibold"
                        style={{
                          backgroundColor: st.bg,
                          borderColor: st.border,
                          color: st.color,
                        }}
                      >
                        {m.stage === 'shipped' ? (
                          <CheckCircle2 className="h-3 w-3" />
                        ) : (
                          <Compass className="h-3 w-3" />
                        )}
                        <span>{pick(m.stageLabel, lang)}</span>
                      </span>
                    </div>

                    <h3 className="mt-3 font-display text-base font-medium" style={{ color: 'var(--accent-bright)' }}>
                      {pick(m.title, lang)}
                    </h3>

                    <p className="mt-2 text-xs leading-relaxed sm:text-[13px]" style={{ color: 'var(--ink-2)' }}>
                      <InlineCodeText text={pick(m.summary, lang)} />
                    </p>

                    <ul className="mt-4 space-y-2 text-xs" style={{ color: 'var(--ink)' }}>
                      {m.items.map((item) => (
                        <li key={item.en} className="flex items-start gap-2">
                          <span
                            aria-hidden="true"
                            className="mt-1.5 h-1.5 w-1.5 shrink-0 rotate-45"
                            style={{ backgroundColor: st.color }}
                          />
                          <span>
                            <InlineCodeText text={pick(item, lang)} />
                          </span>
                        </li>
                      ))}
                    </ul>
                  </div>

                  <div
                    className="mt-5 flex items-start gap-2 rounded-lg border p-3 font-mono text-[10.5px] leading-relaxed"
                    style={{
                      backgroundColor: 'var(--code-bg)',
                      borderColor: 'var(--border)',
                      color: 'var(--muted)',
                    }}
                  >
                    <Shield className="mt-0.5 h-3.5 w-3.5 shrink-0" style={{ color: st.color }} />
                    <span>{pick(m.honestNote, lang)}</span>
                  </div>
                </div>
              </StaggerItem>
            )
          })}
        </StaggerGrid>

        {/* Published 0.2.0 Architecture Blueprints Bar */}
        <RevealInView className="mt-6">
          <div className="ic-card flex flex-wrap items-center justify-between gap-4 rounded-xl p-5">
            <div className="flex items-center gap-2.5 text-xs sm:text-sm" style={{ color: 'var(--ink-2)' }}>
              <FileText className="h-4 w-4 shrink-0" style={{ color: 'var(--accent)' }} />
              <span>
                {lang === 'id'
                  ? 'Baca 5 dokumen blueprint terbuka (v0.1.9 freeze specs) langsung di repositori:'
                  : 'Inspect all 5 published architecture blueprints (v0.1.9 freeze specs) on GitHub:'}
              </span>
            </div>

            <div className="flex flex-wrap gap-2">
              {BLUEPRINT_DOCS.map((doc) => (
                <a
                  key={doc.label}
                  href={doc.href}
                  target="_blank"
                  rel="noreferrer"
                  className="inline-flex items-center gap-1 rounded-md border px-2.5 py-1 font-mono text-[11px] transition-colors hover:bg-[var(--subtle)]"
                  style={{
                    backgroundColor: 'var(--code-bg)',
                    borderColor: 'var(--border)',
                    color: 'var(--accent-bright)',
                  }}
                >
                  <span>{doc.label}</span>
                  <ArrowUpRight className="h-3 w-3" />
                </a>
              ))}
            </div>
          </div>
        </RevealInView>
      </div>
    </section>
  )
}
