import { Cpu, Info } from 'lucide-react'
import { RevealInView, StaggerGrid, StaggerItem } from '../components/MotionPrimitives'
import { SectionHeader } from '../components/SiliconPrimitives'
import { useApp } from '../context/AppContext'
import { COMPARISON_BARS, HOST_SPECS, MICROBENCH_ROWS } from '../data/benchmarks'
import { WORKSPACE_VERSION } from '../data/releases'
import { pick } from '../i18n/translations'

export function BenchmarksSection() {
  const { lang } = useApp()

  return (
    <section id="benchmarks" className="relative z-10 py-14 sm:py-18">
      <div className="mx-auto max-w-7xl px-5 sm:px-8 lg:px-12">
        <RevealInView>
          <SectionHeader
            bus="03"
            eyebrow={lang === 'id' ? 'Benchmark Terverifikasi' : 'Verified Hardware Benchmarks'}
            title={
              lang === 'id'
                ? 'Diukur nyata di laptop kelas 4 GiB RAM. Nol angka rekayasa.'
                : 'Measured on a 4 GiB RAM class laptop. Zero fabricated numbers.'
            }
            subtitle={
              lang === 'id'
                ? 'Seluruh angka di bawah diukur langsung pada host referensi Linux x86_64 Wayland hemat daya dengan Mesa OpenGL terintegrasi dan HDD standar.'
                : 'Every figure below was measured directly on a constrained Linux x86_64 Wayland reference machine with integrated Mesa OpenGL and a mechanical HDD.'
            }
          />
        </RevealInView>

        {/* Reference Host Spec Strip */}
        <RevealInView className="mt-8">
          <div className="ic-card rounded-2xl p-5">
            <div
              className="mb-3.5 flex items-center gap-2 font-mono text-[11px] uppercase tracking-[0.16em]"
              style={{ color: 'var(--accent)' }}
            >
              <Cpu className="h-3.5 w-3.5" />
              <span>{lang === 'id' ? 'Profil Host Referensi' : 'Reference Workstation Profile'}</span>
            </div>
            <div className="grid gap-2.5 font-mono text-xs sm:grid-cols-2 lg:grid-cols-3">
              {Object.entries(HOST_SPECS).map(([k, v]) => (
                <div
                  key={k}
                  className="rounded-lg border p-3"
                  style={{ backgroundColor: 'var(--code-bg)', borderColor: 'var(--border)' }}
                >
                  <div className="text-[10px] uppercase" style={{ color: 'var(--muted)' }}>
                    {k}
                  </div>
                  <div className="mt-0.5 text-[11.5px]" style={{ color: 'var(--ink)' }}>
                    {v}
                  </div>
                </div>
              ))}
            </div>
          </div>
        </RevealInView>

        {/* ZERTA vs Electron Comparison Bars */}
        <StaggerGrid className="mt-6 grid gap-4 lg:grid-cols-3">
          {COMPARISON_BARS.map((bar) => {
            const zertaPct = Math.max(6, Math.round((bar.zertaValue / bar.legacyValue) * 100))
            return (
              <StaggerItem key={bar.label.en}>
                <div className="ic-card flex h-full flex-col justify-between rounded-xl p-6">
                  <div className="text-sm font-semibold" style={{ color: 'var(--ink)' }}>
                    {pick(bar.label, lang)}
                  </div>

                  <div className="mt-5 space-y-4">
                    <div>
                      <div className="flex justify-between font-mono text-xs">
                        <span style={{ color: 'var(--accent-bright)' }}>ZERTA v{WORKSPACE_VERSION}</span>
                        <span className="tabular" style={{ color: 'var(--ink)' }}>
                          {bar.zertaValue} {bar.unit}
                        </span>
                      </div>
                      <div
                        className="mt-1.5 h-2.5 w-full overflow-hidden rounded-full"
                        style={{ backgroundColor: 'var(--subtle)' }}
                      >
                        <div
                          className="h-full rounded-full"
                          style={{ width: `${zertaPct}%`, backgroundColor: 'var(--accent)' }}
                        />
                      </div>
                      <div className="mt-1 text-[11px]" style={{ color: 'var(--muted)' }}>
                        {bar.zertaLabel}
                      </div>
                    </div>

                    <div>
                      <div className="flex justify-between font-mono text-xs">
                        <span style={{ color: 'var(--muted)' }}>eDEX-UI v2.2.8</span>
                        <span className="tabular" style={{ color: 'var(--ink-2)' }}>
                          ~{bar.legacyValue} {bar.unit}
                        </span>
                      </div>
                      <div
                        className="mt-1.5 h-2.5 w-full overflow-hidden rounded-full"
                        style={{ backgroundColor: 'var(--subtle)' }}
                      >
                        <div
                          className="h-full w-full rounded-full"
                          style={{ backgroundColor: 'rgba(255,255,255,0.16)' }}
                        />
                      </div>
                      <div className="mt-1 text-[11px]" style={{ color: 'var(--muted)' }}>
                        {bar.legacyLabel}
                      </div>
                    </div>
                  </div>
                </div>
              </StaggerItem>
            )
          })}
        </StaggerGrid>

        {/* 9 Microbenchmarks & Frame Pacing Table */}
        <RevealInView className="mt-8">
          <div className="ic-card overflow-hidden rounded-2xl">
            <div
              className="flex flex-wrap items-center justify-between gap-2 border-b px-6 py-4"
              style={{ borderColor: 'var(--border)' }}
            >
              <h3 className="font-display text-base font-medium" style={{ color: 'var(--ink)' }}>
                {lang === 'id'
                  ? '9 Microbenchmark & Render Frame Pacing (--release)'
                  : '9 Release Microbenchmarks & Headless Frame Pacing'}
              </h3>
              <span className="font-mono text-[11px]" style={{ color: 'var(--muted)' }}>
                cargo run --release --example phase8_bench
              </span>
            </div>

            <div className="overflow-x-auto">
              <table className="w-full text-left text-xs sm:text-sm">
                <thead style={{ backgroundColor: 'var(--code-bg)' }}>
                  <tr
                    className="border-b font-mono text-[11px]"
                    style={{ borderColor: 'var(--border)', color: 'var(--muted)' }}
                  >
                    <th className="px-5 py-3">Benchmark</th>
                    <th className="px-4 py-3 text-right">Iters</th>
                    <th className="px-4 py-3 text-right">p50 (µs)</th>
                    <th className="px-4 py-3 text-right">p95 (µs)</th>
                    <th className="px-4 py-3 text-right">p99 (µs)</th>
                    <th className="px-5 py-3">{lang === 'id' ? 'Ringkasan' : 'Summary'}</th>
                  </tr>
                </thead>
                <tbody className="divide-y" style={{ borderColor: 'var(--border)' }}>
                  {MICROBENCH_ROWS.map((row) => (
                    <tr key={row.name}>
                      <td
                        className="whitespace-nowrap px-5 py-3 font-mono text-xs font-medium"
                        style={{ color: 'var(--ink)' }}
                      >
                        {row.name}
                      </td>
                      <td className="tabular px-4 py-3 text-right font-mono text-xs" style={{ color: 'var(--muted)' }}>
                        {row.iterations}
                      </td>
                      <td
                        className="tabular px-4 py-3 text-right font-mono text-xs font-semibold"
                        style={{ color: 'var(--accent-bright)' }}
                      >
                        {row.p50Us}
                      </td>
                      <td className="tabular px-4 py-3 text-right font-mono text-xs" style={{ color: 'var(--ink-2)' }}>
                        {row.p95Us}
                      </td>
                      <td className="tabular px-4 py-3 text-right font-mono text-xs" style={{ color: 'var(--ink-2)' }}>
                        {row.p99Us}
                      </td>
                      <td className="px-5 py-3 text-xs" style={{ color: 'var(--ink-2)' }}>
                        {pick(row.summary, lang)}
                      </td>
                    </tr>
                  ))}
                </tbody>
              </table>
            </div>
          </div>

          <div
            className="mt-4 flex items-start gap-3 rounded-xl border p-4 text-xs leading-relaxed backdrop-blur-md"
            style={{
              backgroundColor: 'var(--surface-glass)',
              borderColor: 'var(--border)',
              color: 'var(--ink-2)',
            }}
          >
            <Info className="mt-0.5 h-4 w-4 shrink-0" style={{ color: 'var(--accent)' }} />
            <div>
              <strong style={{ color: 'var(--ink)' }}>
                {lang === 'id' ? 'Catatan GPU Lama & Ruang Lingkup:' : 'Legacy GPU Pre-Probe & Scope:'}
              </strong>{' '}
              {lang === 'id'
                ? 'Sejak v0.1.5, --renderer auto menjalankan pra-probe DRM/Vulkan < 1 ms dan menyimpan hasil pilihan backend per sidik jari GPU+kernel di state.db, sehingga GPU Intel lama langsung masuk OpenGL tanpa stall Vulkan/llvmpipe. Dua benchmark egui mengukur layout + teselasi CPU secara headless.'
                : 'Since v0.1.5, --renderer auto runs a < 1 ms Linux DRM/Vulkan pre-probe and caches the selected backend per GPU+kernel fingerprint in state.db, skipping Vulkan/llvmpipe stalls on older integrated GPUs. The two egui frame benchmarks measure headless CPU layout + tessellation.'}
            </div>
          </div>
        </RevealInView>
      </div>
    </section>
  )
}
