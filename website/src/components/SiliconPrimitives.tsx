import type { MouseEvent } from 'react'

export function handleSpotlight(e: MouseEvent<HTMLElement>) {
  const rect = e.currentTarget.getBoundingClientRect()
  e.currentTarget.style.setProperty('--mx', `${e.clientX - rect.left}px`)
  e.currentTarget.style.setProperty('--my', `${e.clientY - rect.top}px`)
}

export function SectionEyebrow({ index, label }: { index: string; label: string }) {
  return (
    <div className="inline-flex items-center justify-center gap-2 font-mono text-[10px] tracking-[0.16em] uppercase sm:gap-3 sm:text-[11px] sm:tracking-[0.22em]">
      <span
        aria-hidden="true"
        className="h-px w-4 shrink-0 sm:w-7"
        style={{ backgroundColor: 'rgba(var(--accent-rgb), 0.45)' }}
      />
      <span className="shrink-0" style={{ color: 'var(--accent-bright)' }}>
        {index}
      </span>
      <span
        aria-hidden="true"
        className="h-1.5 w-1.5 shrink-0 rotate-45 border"
        style={{ backgroundColor: '#050811', borderColor: 'var(--accent)' }}
      />
      <span className="whitespace-nowrap" style={{ color: 'var(--ink)' }}>
        {label}
      </span>
      <span
        aria-hidden="true"
        className="h-px w-4 shrink-0 sm:w-7"
        style={{ backgroundColor: 'rgba(var(--accent-rgb), 0.45)' }}
      />
    </div>
  )
}

export function PedimentRule({ className = 'mt-6' }: { className?: string }) {
  return (
    <div aria-hidden="true" className={`${className} flex items-center justify-center gap-3`}>
      <span
        className="h-px w-16 sm:w-24"
        style={{
          background: 'linear-gradient(to right, transparent, rgba(var(--accent-rgb), 0.56))',
        }}
      />
      <span
        className="h-2 w-2 rotate-45 border"
        style={{
          backgroundColor: '#050811',
          borderColor: 'var(--accent-bright)',
        }}
      />
      <span
        className="h-px w-16 sm:w-24"
        style={{
          background: 'linear-gradient(to left, transparent, rgba(var(--accent-rgb), 0.56))',
        }}
      />
    </div>
  )
}

const DIVIDER_TICKS = Array.from({ length: 29 }, (_, i) => {
  const x = 280 + i * 31.4
  const major = i % 4 === 0
  const center = i === 14
  return { i, x, major, center }
})

/**
 * Centered architectural architrave separator echoing verdamt.github.io
 * with subtle silicon-bus micro-vias and a centered diamond apex.
 */
export function SectionDivider({ compact = false }: { compact?: boolean }) {
  return (
    <div
      aria-hidden="true"
      className={`pointer-events-none relative mx-auto w-full max-w-[1440px] select-none overflow-hidden ${
        compact ? 'h-[66px] sm:h-[78px]' : 'h-[78px] sm:h-[94px]'
      }`}
    >
      <svg
        viewBox="0 0 1440 94"
        preserveAspectRatio="xMidYMin slice"
        className="h-full w-full"
        fill="none"
        shapeRendering="geometricPrecision"
      >
        <line x1="64" y1="30" x2="1376" y2="30" stroke="#020408" strokeOpacity="0.95" strokeWidth="2.4" />
        <line x1="64" y1="28" x2="1376" y2="28" stroke="var(--accent)" strokeOpacity="0.28" strokeWidth="1.1" />
        <line x1="160" y1="39" x2="1280" y2="39" stroke="var(--accent)" strokeOpacity="0.12" strokeWidth="1" />

        {DIVIDER_TICKS.map((t) => (
          <line
            key={t.i}
            x1={t.x}
            y1="28"
            x2={t.x}
            y2={t.center ? '49' : t.major ? '41' : '35'}
            stroke="var(--accent)"
            strokeOpacity={t.center ? '0.78' : t.major ? '0.32' : '0.14'}
            strokeWidth={t.center ? '1.4' : t.major ? '1.1' : '0.9'}
          />
        ))}

        {/* Flanking terminal micro-vias */}
        <circle cx="64" cy="28" r="3" fill="#050811" stroke="var(--accent)" strokeOpacity="0.48" strokeWidth="1.1" />
        <circle cx="1376" cy="28" r="3" fill="#050811" stroke="var(--accent)" strokeOpacity="0.48" strokeWidth="1.1" />

        {/* Center diamond apex */}
        <polygon
          points="720,16 728,28 720,40 712,28"
          fill="#050811"
          stroke="var(--accent-bright)"
          strokeOpacity="0.78"
          strokeWidth="1.3"
        />
        <circle cx="720" cy="28" r="2" fill="var(--accent-bright)" />
      </svg>
    </div>
  )
}
