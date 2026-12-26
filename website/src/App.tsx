import { Suspense, lazy, useEffect, useRef, useState } from 'react'
import { Navbar } from './components/Navbar'
import { AppProvider } from './context/AppContext'
import { HeroSection } from './sections/HeroSection'

const ZertaSections = lazy(() => import('./sections/ZertaSections'))

function ZertaBody() {
  const [mountBelowFold, setMountBelowFold] = useState(false)
  const sentinelRef = useRef<HTMLDivElement | null>(null)

  useEffect(() => {
    if (mountBelowFold) return
    const activate = () => setMountBelowFold(true)
    const hash = window.location.hash.trim()
    if (hash && hash !== '#top') {
      activate()
      return
    }
    const sentinel = sentinelRef.current
    const io =
      sentinel && typeof IntersectionObserver !== 'undefined'
        ? new IntersectionObserver(
            ([entry]) => {
              if (entry?.isIntersecting) {
                activate()
                io?.disconnect()
              }
            },
            { rootMargin: '220px 0px' },
          )
        : null
    if (io && sentinel) io.observe(sentinel)

    window.addEventListener('scroll', activate, { passive: true, once: true })
    window.addEventListener('touchstart', activate, { passive: true, once: true })
    window.addEventListener('pointerdown', activate, { passive: true, once: true })
    window.addEventListener('keydown', activate, { passive: true, once: true })
    window.addEventListener('verdamt:mount-sections', activate, { once: true })

    return () => {
      io?.disconnect()
      window.removeEventListener('scroll', activate)
      window.removeEventListener('touchstart', activate)
      window.removeEventListener('pointerdown', activate)
      window.removeEventListener('keydown', activate)
      window.removeEventListener('verdamt:mount-sections', activate)
    }
  }, [mountBelowFold])

  return (
    <div className="relative flex min-h-screen flex-col">
      <Navbar />

      <main className="flex-1">
        {/* Sharpened & Expanded Hero + Living Gold Silicon Processor Die + 2-Tab Plate */}
        <HeroSection />

        {/* Unified Pure Obsidian-Black & Antique-Gold Portal Canvas: Section I -> IV -> Footer */}
        <div ref={sentinelRef}>
          {mountBelowFold ? (
            <Suspense fallback={<div className="projects-myth-section min-h-screen" aria-hidden="true" />}>
              <ZertaSections />
            </Suspense>
          ) : (
            <div className="projects-myth-section min-h-screen" aria-hidden="true" />
          )}
        </div>
      </main>
    </div>
  )
}

export function App() {
  return (
    <AppProvider>
      <ZertaBody />
    </AppProvider>
  )
}

export default App
