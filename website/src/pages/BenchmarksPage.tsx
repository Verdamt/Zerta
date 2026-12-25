import { Cpu, Gauge, Info } from 'lucide-react'
import { RevealInView, StaggerGrid, StaggerItem } from '../components/MotionPrimitives'
import { useApp } from '../context/AppContext'
import { COMPARISON_BARS, HOST_SPECS, MICROBENCH_ROWS } from '../data/benchmarks'
import { pick } from '../i18n/translations'

export function BenchmarksPage() {
  const { lang } = useApp()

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
              <Gauge className="h-3.5 w-3.5" />
              <span>Measured on Real Hardware · Zero Fabricated Numbers</span>
            </span>
            <h1 className="mt-5 font-display text-3xl font-medium sm:text-5xl" style={{ color: 'var(--ink)' }}>
              {lang === 'id'
                ? 'Performa terukur di laptop kelas 4 GiB RAM.'
                : 'Measured performance on a 4 GiB RAM laptop.'}
            </h1>
            <p className="mt-4 text-base leading-relaxed sm:text-lg" style={{ color: 'var(--ink-2)' }}>
              {lang === 'id'
                ? 'Semua angka di halaman ini diukur langsung pada laptop referensi Linux x86_64 Wayland kelas hemat daya (Dual-Core + 4 GiB RAM + HDD).'
                : 'Every number on this page is measured directly on a constrained low-power Linux x86_64 Wayland reference laptop (Dual-Core + 4 GiB RAM + HDD).'}
            </p>
          </div>

          {/* Host Spec Strip */}
          <div className="zerta-card mt-10 rounded-2xl p-5 sm:p-6">
            <div className="mb-4 flex items-center gap-2 font-mono text-xs uppercase tracking-[0.14em]" style={{ color: 'var(--accent)' }}>
              <Cpu className="h-3.5 w-3.5" />
              <span>{lang === 'id' ? 'Spesifikasi Host Pengujian' : 'Benchmark Workstation Specs'}</span>
            </div>
            <div className="grid gap-3 font-mono text-xs sm:grid-cols-2 lg:grid-cols-3">
              {Object.entries(HOST_SPECS).map(([k, v]) => (
                <div
                  key={k}
                  className="rounded-lg border p-3"
                  style={{ backgroundColor: 'var(--code-bg)', borderColor: 'var(--border)' }}
                >
                  <div className="text-[10px] uppercase" style={{ color: 'var(--muted)' }}>
                    {k}
                  </div>
                  <div className="mt-1" style={{ color: 'var(--ink)' }}>
                    {v}
                  </div>
                </div>
              ))}
            </div>
          </div>
        </div>
      </section>

      {/* ZERTA vs Electron Visual Comparison */}
      <section className="border-b" style={{ borderColor: 'var(--border)' }}>
        <div className="mx-auto max-w-7xl px-6 py-16 sm:px-10 lg:px-12">
          <RevealInView>
            <h2 className="font-display text-2xl font-medium sm:text-3xl" style={{ color: 'var(--ink)' }}>
              {lang === 'id'
                ? 'ZERTA Rust Native vs Referensi Electron'
                : 'ZERTA Rust Native vs Electron Reference'}
            </h2>
          </RevealInView>

          <StaggerGrid className="mt-8 grid gap-5 lg:grid-cols-3">
            {COMPARISON_BARS.map((bar) => {
              const zertaPct = Math.max(6, Math.round((bar.zertaValue / bar.legacyValue) * 100))
              return (
                <StaggerItem key={bar.label.en}>
                  <div className="zerta-card flex h-full flex-col justify-between rounded-xl p-6">
                    <div className="text-sm font-semibold" style={{ color: 'var(--ink)' }}>
                      {pick(bar.label, lang)}
                    </div>

                    <div className="mt-6 space-y-4">
                      <div>
                        <div className="flex justify-between font-mono text-xs">
                          <span style={{ color: 'var(--accent)' }}>ZERTA v0.1.3</span>
                          <span style={{ color: 'var(--ink)' }}>{bar.zertaValue} {bar.unit}</span>
                        </div>
                        <div className="mt-1.5 h-2.5 w-full overflow-hidden rounded-full" style={{ backgroundColor: 'var(--subtle)' }}>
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
                          <span style={{ color: 'var(--ink-2)' }}>~{bar.legacyValue} {bar.unit}</span>
                        </div>
                        <div className="mt-1.5 h-2.5 w-full overflow-hidden rounded-full" style={{ backgroundColor: 'var(--subtle)' }}>
                          <div
                            className="h-full w-full rounded-full"
                            style={{ backgroundColor: 'var(--border-strong)' }}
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
        </div>
      </section>

      {/* Microbenchmark Table */}
      <section className="mx-auto max-w-7xl px-6 py-16 sm:px-10 lg:px-12">
        <RevealInView>
          <h2 className="font-display text-2xl font-medium sm:text-3xl" style={{ color: 'var(--ink)' }}>
            {lang === 'id'
              ? '9 Microbenchmark & Render Frame Pacing (--release)'
              : '9 Optimized Microbenchmarks & Render Pacing (--release)'}
          </h2>
          <p className="mt-2 font-mono text-xs" style={{ color: 'var(--muted)' }}>
            cargo run --offline --release --example phase8_bench · Headless RSS: 30.9 MiB / PSS: 28.7 MiB
          </p>

          <div className="mt-6 overflow-x-auto rounded-xl border" style={{ borderColor: 'var(--border)' }}>
            <table className="w-full text-left text-sm">
              <thead style={{ backgroundColor: 'var(--surface)' }}>
                <tr className="border-b font-mono text-xs" style={{ borderColor: 'var(--border)', color: 'var(--muted)' }}>
                  <th className="px-4 py-3">Benchmark</th>
                  <th className="px-4 py-3 text-right">Iters</th>
                  <th className="px-4 py-3 text-right">Mean (µs)</th>
                  <th className="px-4 py-3 text-right">p50 (µs)</th>
                  <th className="px-4 py-3 text-right">p95 (µs)</th>
                  <th className="px-4 py-3 text-right">p99 (µs)</th>
                  <th className="px-4 py-3">{lang === 'id' ? 'Catatan' : 'Notes'}</th>
                </tr>
              </thead>
              <tbody className="divide-y" style={{ borderColor: 'var(--border)' }}>
                {MICROBENCH_ROWS.map((row) => (
                  <tr key={row.name} style={{ backgroundColor: 'var(--bg)' }}>
                    <td className="whitespace-nowrap px-4 py-3 font-mono text-xs font-medium" style={{ color: 'var(--ink)' }}>
                      {row.name}
                    </td>
                    <td className="px-4 py-3 text-right font-mono text-xs" style={{ color: 'var(--muted)' }}>
                      {row.iterations}
                    </td>
                    <td className="px-4 py-3 text-right font-mono text-xs" style={{ color: 'var(--ink-2)' }}>
                      {row.meanUs}
                    </td>
                    <td className="px-4 py-3 text-right font-mono text-xs font-semibold" style={{ color: 'var(--accent)' }}>
                      {row.p50Us}
                    </td>
                    <td className="px-4 py-3 text-right font-mono text-xs" style={{ color: 'var(--ink-2)' }}>
                      {row.p95Us}
                    </td>
                    <td className="px-4 py-3 text-right font-mono text-xs" style={{ color: 'var(--ink-2)' }}>
                      {row.p99Us}
                    </td>
                    <td className="px-4 py-3 text-xs" style={{ color: 'var(--ink-2)' }}>
                      {pick(row.summary, lang)}
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>

          {/* Honest Caveat Box */}
          <div
            className="mt-6 flex items-start gap-3 rounded-xl border p-4 text-xs leading-relaxed"
            style={{
              backgroundColor: 'var(--surface)',
              borderColor: 'var(--border)',
              color: 'var(--ink-2)',
            }}
          >
            <Info className="mt-0.5 h-4 w-4 shrink-0" style={{ color: 'var(--accent)' }} />
            <div>
              <strong style={{ color: 'var(--ink)' }}>
                {lang === 'id' ? 'Catatan GPU Lama & Ruang Lingkup Pengukuran:' : 'Legacy GPU Note & Measurement Scope:'}
              </strong>{' '}
              {lang === 'id'
                ? 'Mulai v0.1.5, mode --renderer auto menjalankan pra-probe DRM/Vulkan < 1 ms dan menyimpan hasil pilihan backend per sidik jari GPU+kernel di state.db, sehingga GPU Intel lama langsung memilih OpenGL tanpa jeda probing Vulkan/llvmpipe (init pasca-adapter ~118 ms). Dua benchmark egui mengukur layout + teselasi CPU secara headless; latensi present compositor live, steady-state 60s idle CPU, dan RSS live 5-tab belum diukur terpisah di sesi otomatis.'
                : 'Starting in v0.1.5, --renderer auto runs a < 1 ms Linux DRM/Vulkan pre-probe and caches the auto-selected backend per GPU+kernel fingerprint in state.db, so older integrated GPUs jump straight to OpenGL without the Vulkan/llvmpipe probing stall (post-adapter engine init is ~118 ms). The two egui benchmarks measure headless CPU layout + tessellation; live compositor present latency, 60s steady-state idle CPU, and 5-tab live RSS were not separately recorded in this automated pass.'}
            </div>
          </div>
        </RevealInView>
      </section>
    </div>
  )
}
