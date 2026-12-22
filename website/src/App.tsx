import { AnimatePresence, MotionConfig, motion } from 'motion/react'
import { Footer } from './components/Footer'
import { Navbar } from './components/Navbar'
import { PageFlowNav } from './components/PageFlowNav'
import { AppProvider, useApp } from './context/AppContext'
import { ArchitecturePage } from './pages/ArchitecturePage'
import { BenchmarksPage } from './pages/BenchmarksPage'
import { DownloadPage } from './pages/DownloadPage'
import { FeaturesPage } from './pages/FeaturesPage'
import { OverviewPage } from './pages/OverviewPage'

function PageRouter() {
  const { page } = useApp()

  return (
    <div className="relative flex min-h-screen flex-col">
      <Navbar />
      <AnimatePresence mode="wait">
        <motion.main
          key={page}
          initial={{ opacity: 0, y: 10 }}
          animate={{ opacity: 1, y: 0 }}
          exit={{ opacity: 0, y: -6 }}
          transition={{ duration: 0.24, ease: [0.22, 1, 0.36, 1] }}
          className="flex-1"
        >
          {page === 'overview' && <OverviewPage />}
          {page === 'architecture' && <ArchitecturePage />}
          {page === 'features' && <FeaturesPage />}
          {page === 'benchmarks' && <BenchmarksPage />}
          {page === 'download' && <DownloadPage />}
          <PageFlowNav />
        </motion.main>
      </AnimatePresence>
      <Footer />
    </div>
  )
}

export function App() {
  return (
    <MotionConfig reducedMotion="user">
      <AppProvider>
        <PageRouter />
      </AppProvider>
    </MotionConfig>
  )
}

export default App
