import { MotionConfig } from 'motion/react'
import { Footer } from './components/Footer'
import { HudPreview } from './components/HudPreview'
import { RevealInView } from './components/MotionPrimitives'
import { Navbar } from './components/Navbar'
import { PedimentRule, SectionDivider, SectionEyebrow } from './components/SiliconPrimitives'
import { AppProvider, useApp } from './context/AppContext'
import { CapabilitiesSection } from './sections/CapabilitiesSection'
import { DownloadPlateSection } from './sections/DownloadPlateSection'
import { HeroSection } from './sections/HeroSection'
import { SpecsDirectorySection } from './sections/SpecsDirectorySection'

function FlagshipPage() {
  const { lang } = useApp()

  return (
    <div className="relative flex min-h-screen flex-col">
      <Navbar />

      <main className="flex-1">
        {/* Asymmetric VERDAMT Hero + Living Silicon Processor Die + 8-Item Sponsor Ticker */}
        <HeroSection />

        {/* Unified Chiaroscuro Observatory Canvas: Section I -> IV -> Footer */}
        <div className="projects-myth-section relative overflow-hidden">
          <div aria-hidden="true" className="projects-blueprint-grid" />

          {/* I — Interactive Cockpit */}
          <section id="cockpit" className="relative z-10 pt-20 pb-20 sm:pt-24 sm:pb-24">
            <div className="mx-auto max-w-7xl px-5 sm:px-10 lg:px-12">
              <RevealInView className="mx-auto flex max-w-2xl flex-col items-center text-center">
                <SectionEyebrow
                  index="I"
                  label={lang === 'id' ? 'Kokpit Interaktif' : 'Interactive Cockpit'}
                />
                <h2
                  className="font-editorial mt-5 text-4xl font-normal leading-[1.06] sm:text-5xl lg:text-[3.35rem]"
                  style={{ color: '#ffffff', textShadow: '0 4px 28px rgba(2, 4, 8, 0.9)' }}
                >
                  {lang === 'id'
                    ? 'Coba langsung ruang kerjanya.'
                    : 'Inspect the workspace, live.'}
                </h2>
                <PedimentRule />
              </RevealInView>

              <RevealInView delay={0.06} className="mt-10 sm:mt-12">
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
      </main>
    </div>
  )
}

export function App() {
  return (
    <MotionConfig reducedMotion="user">
      <AppProvider>
        <FlagshipPage />
      </AppProvider>
    </MotionConfig>
  )
}

export default App
