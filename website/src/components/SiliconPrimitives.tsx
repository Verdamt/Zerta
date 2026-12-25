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
        style={{ backgroundColor: 'rgba(200, 174, 116, 0.5)' }}
      />
      <span className="shrink-0" style={{ color: 'var(--gold-bright)' }}>
        {index}
      </span>
      <span
        aria-hidden="true"
        className="h-1.5 w-1.5 shrink-0 rotate-45 border"
        style={{ backgroundColor: '#040406', borderColor: 'var(--gold-bright)' }}
      />
      <span className="whitespace-nowrap" style={{ color: 'var(--ink)' }}>
        {label}
      </span>
      <span
        aria-hidden="true"
        className="h-px w-4 shrink-0 sm:w-7"
        style={{ backgroundColor: 'rgba(200, 174, 116, 0.5)' }}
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
          background: 'linear-gradient(to right, transparent, rgba(227, 206, 157, 0.6))',
        }}
      />
      <span
        className="h-2 w-2 rotate-45 border"
        style={{
          backgroundColor: '#040406',
          borderColor: 'var(--gold-bright)',
        }}
      />
      <span
        className="h-px w-16 sm:w-24"
        style={{
          background: 'linear-gradient(to left, transparent, rgba(227, 206, 157, 0.6))',
        }}
      />
    </div>
  )
}

const DIVIDER_TICKS = Array.from({ length: 33 }, (_, i) => {
  const x = 240 + i * 30
  const major = i % 4 === 0
  const center = i === 16
  return { i, x, major, center }
})

/**
 * Centered Obsidian-Black & Antique-Gold Architrave Separator
 * echoing verdamt.github.io's portal divider in pure black & gold.
 */
export function SectionDivider({ compact = false }: { compact?: boolean }) {
  return (
    <div
      aria-hidden="true"
      className={`pointer-events-none relative mx-auto w-full max-w-[1480px] select-none overflow-hidden ${
        compact ? 'h-[78px] sm:h-[92px]' : 'h-[92px] sm:h-[112px]'
      }`}
    >
      <svg
        viewBox="0 0 1440 112"
        preserveAspectRatio="xMidYMin slice"
        className="h-full w-full"
        fill="none"
        shapeRendering="geometricPrecision"
      >
        {/* Subtle Gold Vault Echo Arc */}
        <path
          d="M 300 112 A 480 480 0 0 1 1140 112"
          stroke="#C8AE74"
          strokeOpacity="0.14"
          strokeWidth="1"
          strokeDasharray="4 9"
        />
        <ellipse cx="720" cy="112" rx="310" ry="58" stroke="#C8AE74" strokeOpacity="0.11" strokeWidth="1" />

        {/* Carved Pitch-Black Shadow + Crisp Antique-Gold Double Rules */}
        <line x1="56" y1="30" x2="1384" y2="30" stroke="#020203" strokeOpacity="0.96" strokeWidth="2.5" />
        <line x1="56" y1="28" x2="1384" y2="28" stroke="#E3CE9D" strokeOpacity="0.34" strokeWidth="1.15" />
        <line x1="140" y1="39" x2="1300" y2="39" stroke="#020203" strokeOpacity="0.88" strokeWidth="2" />
        <line x1="140" y1="37" x2="1300" y2="37" stroke="#C8AE74" strokeOpacity="0.16" strokeWidth="1" />

        {DIVIDER_TICKS.map((t) => (
          <line
            key={t.i}
            x1={t.x}
            y1="28"
            x2={t.x}
            y2={t.center ? '50' : t.major ? '42' : '35'}
            stroke="#E3CE9D"
            strokeOpacity={t.center ? '0.84' : t.major ? '0.38' : '0.16'}
            strokeWidth={t.center ? '1.5' : t.major ? '1.15' : '0.9'}
          />
        ))}

        {/* Flanking End-Cap Diamonds */}
        <polygon points="56,22 62,28 56,34 50,28" fill="#040406" stroke="#C8AE74" strokeOpacity="0.54" strokeWidth="1.1" />
        <polygon points="1384,22 1390,28 1384,34 1378,28" fill="#040406" stroke="#C8AE74" strokeOpacity="0.54" strokeWidth="1.1" />

        {/* Center Pediment Apex Diamond */}
        <polygon points="720,15 728,28 720,41 712,28" fill="#040406" stroke="#E3CE9D" strokeOpacity="0.82" strokeWidth="1.35" />
        <circle cx="720" cy="28" r="2.1" fill="#E3CE9D" fillOpacity="0.95" />

        {/* Crisp 4-Point Gold Engraved Zenith Star */}
        <g stroke="#020203" strokeOpacity="0.92" strokeWidth="3">
          <line x1="710" y1="74" x2="730" y2="74" />
          <line x1="720" y1="64" x2="720" y2="84" />
        </g>
        <g stroke="#E3CE9D" strokeOpacity="0.85" strokeWidth="1.15">
          <line x1="711" y1="74" x2="729" y2="74" />
          <line x1="720" y1="65" x2="720" y2="83" />
        </g>
        <circle cx="720" cy="74" r="2" fill="#E3CE9D" fillOpacity="0.95" />

        {/* Subtle Flanking Gold Glints */}
        <circle cx="520" cy="74" r="1.4" fill="#C8AE74" fillOpacity="0.52" />
        <circle cx="920" cy="74" r="1.4" fill="#C8AE74" fillOpacity="0.52" />
      </svg>
    </div>
  )
}
