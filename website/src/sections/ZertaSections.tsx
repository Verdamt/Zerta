import { Footer } from '../components/Footer'
import { HudPreview } from '../components/HudPreview'
import { RevealInView } from '../components/MotionPrimitives'
import { ObsidianGoldBackground } from '../components/ObsidianGoldBackground'
import { PedimentRule, SectionDivider, SectionEyebrow } from '../components/SiliconPrimitives'
import { useApp } from '../context/AppContext'
import { CapabilitiesSection } from './CapabilitiesSection'
import { DownloadPlateSection } from './DownloadPlateSection'
import { SpecsDirectorySection } from './SpecsDirectorySection'

export default function ZertaSections() {
  const { lang } = useApp()

  return (
    <div className="projects-myth-section relative overflow-hidden">
      <ObsidianGoldBackground />

      <section id="cockpit" className="relative z-10 pt-28 pb-16 sm:pt-28 sm:pb-24">
        <div className="mx-auto max-w-7xl px-4 sm:px-10 lg:px-12">
          <RevealInView className="mx-auto flex max-w-2xl flex-col items-center text-center">
            <SectionEyebrow
              label={lang === 'id' ? 'Kokpit Interaktif' : 'Interactive Cockpit'}
            />
            <h2
              className="font-editorial mt-5 text-4xl font-normal leading-[1.06] sm:text-5xl lg:text-[3.45rem]"
              style={{ color: 'var(--ink)', textShadow: '0 4px 28px rgba(0, 0, 0, 0.92)' }}
            >
              {lang === 'id' ? (
                <>
                  Coba tata letak kokpit{' '}
                  <em className="italic" style={{ color: 'var(--gold-bright)' }}>
                    langsung di browser.
                  </em>
                </>
              ) : (
                <>
                  Try the cockpit layout{' '}
                  <em className="italic" style={{ color: 'var(--gold-bright)' }}>
                    in your browser.
                  </em>
                </>
              )}
            </h2>
            <PedimentRule />
          </RevealInView>

          {/* Concise "Who it's for" & Differentiation vs. Minimal Native Terminals */}
          <RevealInView delay={0.04} className="mt-8 grid grid-cols-1 gap-3 sm:mt-9 lg:grid-cols-2 lg:gap-4">
            <div
              className="studio-plate project-showcase-plate rounded-xl px-5 py-4"
              style={{ borderColor: 'var(--border)' }}
            >
              <div
                className="font-mono text-[10px] font-semibold tracking-[0.18em] uppercase"
                style={{ color: 'var(--gold-bright)' }}
              >
                {lang === 'id' ? 'Untuk Siapa' : "Who It's For"}
              </div>
              <p className="mt-2 text-xs leading-[1.7] sm:text-[13.5px]" style={{ color: 'var(--ink-2)' }}>
                {lang === 'id'
                  ? 'Developer Linux, sysadmin, dan praktisi keamanan yang menginginkan shell cepat menyatu dengan telemetri sistem live, pemantau koneksi lokal, dan preview file aman dalam satu jendela native.'
                  : 'Linux developers, sysadmins, and security practitioners who want a fast shell paired with live system telemetry, local connection visibility, and safe file previews in one native window.'}
              </p>
            </div>
            <div
              className="studio-plate project-showcase-plate rounded-xl px-5 py-4"
              style={{ borderColor: 'var(--border)' }}
            >
              <div
                className="font-mono text-[10px] font-semibold tracking-[0.18em] uppercase"
                style={{ color: 'var(--gold-bright)' }}
              >
                {lang === 'id'
                  ? 'Kenapa ZERTA dibanding Alacritty, Kitty, atau Ghostty?'
                  : 'Why ZERTA over Alacritty, Kitty, or Ghostty?'}
              </div>
              <p className="mt-2 text-xs leading-[1.7] sm:text-[13.5px]" style={{ color: 'var(--ink-2)' }}>
                {lang === 'id'
                  ? 'Terminal native murni hanya memberi shell cepat — Anda tetap bolak-balik ke htop, ss, dan file manager. ZERTA memadukan PTY alacritty_terminal dengan Inspector Rail lipat dan ruang kerja offline-first dalam satu binary Rust tanpa Electron.'
                  : 'Minimal native terminals give you a fast shell alone — you still juggle htop, ss, and a file manager across windows. ZERTA embeds alacritty_terminal inside an offline-first workspace with a collapsible Inspector Rail and built-in file viewers in one zero-Electron Rust binary.'}
              </p>
            </div>
          </RevealInView>

          <RevealInView delay={0.06} className="mt-6 sm:mt-8">
            <HudPreview />
          </RevealInView>
        </div>
      </section>

      <SectionDivider />

      {/* II — Six Integrated Modules Marquee + Swipeable 01–04 Capabilities Deck */}
      <CapabilitiesSection />

      <SectionDivider />

      {/* III — Compact Tabbed Directory (Benchmarks | 9 Crates | Roadmap 0.2.x) */}
      <SpecsDirectorySection />

      <SectionDivider compact />

      {/* IV — Framed Download & Install Plate */}
      <DownloadPlateSection />

      <Footer />
    </div>
  )
}
