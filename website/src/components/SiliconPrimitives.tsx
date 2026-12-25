export function InlineCodeText({ text }: { text: string }) {
  const parts = text.split(/(`[^`]+`)/g)
  return (
    <>
      {parts.map((part, idx) => {
        if (part.startsWith('`') && part.endsWith('`') && part.length > 2) {
          return (
            <code
              key={idx}
              className="rounded px-1 py-0.5 font-mono text-[0.9em]"
              style={{
                backgroundColor: 'rgba(var(--accent-rgb), 0.1)',
                color: 'var(--ink)',
              }}
            >
              {part.slice(1, -1)}
            </code>
          )
        }
        return <span key={idx}>{part}</span>
      })}
    </>
  )
}

export function SiliconBusDivider({
  busLabel,
  compact = false,
}: {
  busLabel?: string
  compact?: boolean
}) {
  const ticks = Array.from({ length: 29 }, (_, i) => {
    const x = 280 + i * 31.4
    const major = i % 4 === 0
    return { i, x, major }
  })

  return (
    <div
      aria-hidden="true"
      className={`pointer-events-none relative mx-auto w-full max-w-[1440px] select-none overflow-hidden ${
        compact ? 'h-[66px] sm:h-[78px]' : 'h-[78px] sm:h-[94px]'
      }`}
    >
      <svg
        viewBox="0 0 1440 94"
        preserveAspectRatio="xMidYMid slice"
        className="h-full w-full"
        fill="none"
        shapeRendering="geometricPrecision"
      >
        {/* Main horizontal silicon bus track with 45-degree central die-bridge chamfer */}
        <path
          d="M 48 47 L 540 47 L 566 29 L 874 29 L 900 47 L 1392 47"
          stroke="var(--accent)"
          strokeOpacity="0.24"
          strokeWidth="1.2"
        />
        <path
          d="M 140 57 L 552 57 L 574 68 L 866 68 L 888 57 L 1300 57"
          stroke="var(--accent)"
          strokeOpacity="0.14"
          strokeWidth="1"
        />

        {/* Animated running signal pulses across the bus bridge */}
        <path
          d="M 48 47 L 540 47 L 566 29 L 874 29 L 900 47 L 1392 47"
          stroke="var(--accent-bright)"
          strokeWidth="1.7"
          strokeLinecap="round"
          className="bus-pulse-line"
        />
        <path
          d="M 140 57 L 552 57 L 574 68 L 866 68 L 888 57 L 1300 57"
          stroke="var(--accent)"
          strokeWidth="1.35"
          strokeLinecap="round"
          className="bus-pulse-line-delayed"
        />

        {/* Calibrated IC contact pin ticks */}
        {ticks.map((t) => (
          <line
            key={t.i}
            x1={t.x}
            y1={t.major ? '40' : '43'}
            x2={t.x}
            y2={t.major ? '54' : '51'}
            stroke="var(--accent)"
            strokeOpacity={t.major ? '0.32' : '0.14'}
            strokeWidth={t.major ? '1.2' : '0.9'}
          />
        ))}

        {/* Flanking terminal micro-vias */}
        <circle cx="48" cy="47" r="3.5" fill="#050609" stroke="var(--accent)" strokeOpacity="0.55" strokeWidth="1.2" />
        <circle cx="1392" cy="47" r="3.5" fill="#050609" stroke="var(--accent)" strokeOpacity="0.55" strokeWidth="1.2" />
        <circle cx="140" cy="57" r="2.6" fill="#050609" stroke="var(--accent)" strokeOpacity="0.38" strokeWidth="1" />
        <circle cx="1300" cy="57" r="2.6" fill="#050609" stroke="var(--accent)" strokeOpacity="0.38" strokeWidth="1" />

        {/* Central processor socket diamond pad */}
        <polygon
          points="720,33 734,47 720,61 706,47"
          fill="#050609"
          stroke="var(--accent)"
          strokeOpacity="0.72"
          strokeWidth="1.35"
        />
        <circle cx="720" cy="47" r="2.4" fill="var(--accent-bright)" />
      </svg>

      {busLabel && (
        <div
          className="pointer-events-none absolute top-1/2 left-1/2 -translate-x-1/2 translate-y-[18px] font-mono text-[9.5px] tracking-[0.22em] uppercase"
          style={{ color: 'var(--muted)' }}
        >
          {busLabel}
        </div>
      )}
    </div>
  )
}

export function SectionHeader({
  bus,
  eyebrow,
  title,
  subtitle,
  align = 'left',
}: {
  bus: string
  eyebrow: string
  title: string
  subtitle?: string
  align?: 'left' | 'center'
}) {
  const centered = align === 'center'
  return (
    <div className={centered ? 'mx-auto max-w-2xl text-center' : 'max-w-2xl'}>
      <div
        className={`inline-flex items-center gap-2.5 font-mono text-[11px] tracking-[0.18em] uppercase ${
          centered ? 'justify-center' : ''
        }`}
      >
        <span
          aria-hidden="true"
          className="h-2 w-2 rotate-45 border"
          style={{ backgroundColor: 'var(--bg)', borderColor: 'var(--accent)' }}
        />
        <span style={{ color: 'var(--accent)' }}>BUS {bus}</span>
        <span aria-hidden="true" style={{ color: 'var(--border-strong)' }}>
          //
        </span>
        <span style={{ color: 'var(--ink-2)' }}>{eyebrow}</span>
      </div>

      <h2
        className="mt-3 font-display text-2xl font-medium tracking-tight sm:text-3xl lg:text-[38px] lg:leading-[1.12]"
        style={{ color: 'var(--ink)' }}
      >
        {title}
      </h2>

      {subtitle && (
        <p className="mt-3 text-sm leading-relaxed sm:text-base" style={{ color: 'var(--ink-2)' }}>
          {subtitle}
        </p>
      )}
    </div>
  )
}
