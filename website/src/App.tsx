import { MotionConfig } from 'motion/react'
import { ChipDieBackground } from './components/ChipDieBackground'
import { Footer } from './components/Footer'
import { Navbar } from './components/Navbar'
import { SiliconBusDivider } from './components/SiliconPrimitives'
import { AppProvider } from './context/AppContext'
import { BenchmarksSection } from './sections/BenchmarksSection'
import { DownloadSection } from './sections/DownloadSection'
import { HeroCockpitSection } from './sections/HeroCockpitSection'
import { RoadmapSection } from './sections/RoadmapSection'
import { SecuritySection } from './sections/SecuritySection'
import { SubsystemsSection } from './sections/SubsystemsSection'

function FlagshipLayout() {
  return (
    <div className="relative flex min-h-screen flex-col">
      {/* Persistent Living Silicon Processor Die Background */}
      <ChipDieBackground />

      <Navbar />

      <main className="relative z-10 flex-1">
        <HeroCockpitSection />
        <SiliconBusDivider busLabel="CLK // SUBSYSTEM BUS" />

        <SubsystemsSection />
        <SiliconBusDivider busLabel="MEM // SECURITY ISOLATION BUS" />

        <SecuritySection />
        <SiliconBusDivider busLabel="PERF // TELEMETRY BUS" />

        <BenchmarksSection />
        <SiliconBusDivider busLabel="NEXT // PROVENANCE HORIZON" />

        <RoadmapSection />
        <SiliconBusDivider busLabel="PKG // DISTRIBUTION BUS" compact />

        <DownloadSection />
      </main>

      <Footer />
    </div>
  )
}

export function App() {
  return (
    <MotionConfig reducedMotion="user">
      <AppProvider>
        <FlagshipLayout />
      </AppProvider>
    </MotionConfig>
  )
}

export default App
