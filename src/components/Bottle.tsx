import { useEffect, useId, useMemo, useState } from 'react';
import './bottle.css';

export type Mood =
  | 'happy'
  | 'wink'
  | 'determined'
  | 'focused'
  | 'curious'
  | 'calm'
  | 'dreamy'
  | 'sleepy'
  | 'celebrate';

export type BottleAnim = 'idle' | 'enter' | 'drink' | 'celebrate';

const MOOD_BY_CATEGORY: Record<string, Mood> = {
  friendly: 'happy',
  funny: 'wink',
  motivational: 'determined',
  work: 'focused',
  playful_ai: 'curious',
  health: 'calm',
  creative: 'dreamy',
  short: 'happy',
  celebration: 'celebrate',
};

export function moodFor(category: string): Mood {
  return MOOD_BY_CATEGORY[category] ?? 'happy';
}

interface Props {
  /** 0..1 - today's progress; drives the water level. */
  fill: number;
  mood?: Mood;
  /** Changing `animKey` replays `anim`. */
  anim?: BottleAnim;
  animKey?: number;
  size?: number;
  className?: string;
}

const BODY =
  'M50 30 L70 30 L70 40 C70 47 96 50 96 70 L96 146 Q96 170 72 170 L48 170 Q24 170 24 146 L24 70 C24 50 50 47 50 40 Z';

/** A long sine strip; translating it by one wavelength loops seamlessly. */
function wavePath(amp: number, len: number, phase = 0): string {
  let d = `M -120 ${amp * Math.sin(phase)}`;
  for (let x = -120; x <= 240; x += 6) {
    d += ` L ${x} ${(amp * Math.sin((x / len) * Math.PI * 2 + phase)).toFixed(2)}`;
  }
  return d + ' L 240 140 L -120 140 Z';
}

const ANIM_MS: Record<BottleAnim, number> = { idle: 0, enter: 1700, drink: 1400, celebrate: 2000 };

export function Bottle({ fill, mood = 'happy', anim = 'idle', animKey = 0, size = 96, className }: Props) {
  const uid = useId().replace(/:/g, '');
  const [active, setActive] = useState<BottleAnim>(anim);

  useEffect(() => {
    setActive(anim);
    if (anim === 'idle') return;
    const t = window.setTimeout(() => setActive('idle'), ANIM_MS[anim]);
    return () => window.clearTimeout(t);
  }, [anim, animKey]);

  // The face always sits in the water: 0% progress still shows a comfortable level.
  const level = 0.56 + 0.36 * Math.max(0, Math.min(1, fill));
  const waterY = 170 - level * 112;
  const wave1 = useMemo(() => wavePath(3.2, 60), []);
  const wave2 = useMemo(() => wavePath(2.4, 60, Math.PI * 0.7), []);
  const shown: Mood = active === 'celebrate' ? 'celebrate' : mood;

  return (
    <svg
      className={`bottle ${className ?? ''}`}
      data-anim={active}
      data-mood={shown}
      key={animKey}
      viewBox="0 0 120 186"
      width={size}
      height={(size * 186) / 120}
      role="img"
      aria-label={`AQUA water bottle, ${Math.round(fill * 100)} percent of today's goal`}
    >
      <defs>
        <clipPath id={`clip-${uid}`}>
          <path d={BODY} />
        </clipPath>
        <linearGradient id={`water-${uid}`} x1="0" y1="0" x2="0" y2="1">
          <stop offset="0" stopColor="#67e8f9" />
          <stop offset="0.5" stopColor="#22d3ee" />
          <stop offset="1" stopColor="#0d9488" />
        </linearGradient>
        <linearGradient id={`glass-${uid}`} x1="0" y1="0" x2="1" y2="0">
          <stop offset="0" stopColor="#ffffff" stopOpacity="0.10" />
          <stop offset="0.5" stopColor="#ffffff" stopOpacity="0.04" />
          <stop offset="1" stopColor="#ffffff" stopOpacity="0.08" />
        </linearGradient>
        <linearGradient id={`cap-${uid}`} x1="0" y1="0" x2="0" y2="1">
          <stop offset="0" stopColor="#5eead4" />
          <stop offset="1" stopColor="#0f766e" />
        </linearGradient>
      </defs>

      <ellipse className="b-shadow" cx="60" cy="179" rx="30" ry="4.5" fill="#000" opacity="0.35" />

      <g className="b-float">
        <g className="b-body">
          {/* glass */}
          <path d={BODY} fill={`url(#glass-${uid})`} />

          {/* water */}
          <g clipPath={`url(#clip-${uid})`}>
            <g className="b-water" style={{ transform: `translateY(${waterY}px)` }}>
              <g className="b-wave2">
                <path d={wave2} fill="#0ea5b7" opacity="0.55" />
              </g>
              <g className="b-wave1">
                <path d={wave1} fill={`url(#water-${uid})`} />
              </g>
            </g>
            <g className="b-bubbles" fill="#e0fbff">
              <circle cx="40" cy="160" r="2" />
              <circle cx="78" cy="164" r="1.5" />
              <circle cx="58" cy="166" r="1.2" />
            </g>
          </g>

          {/* glass edge and highlight */}
          <path d={BODY} fill="none" stroke="#ffffff" strokeOpacity="0.22" strokeWidth="1.6" />
          <rect x="30" y="74" width="5" height="62" rx="2.5" fill="#ffffff" opacity="0.22" />
          <rect x="30" y="142" width="5" height="8" rx="2.5" fill="#ffffff" opacity="0.18" />

          {/* cap */}
          <rect x="45" y="11" width="30" height="21" rx="6" fill={`url(#cap-${uid})`} />
          <rect x="45" y="11" width="30" height="6" rx="3" fill="#ffffff" opacity="0.25" />
          <g stroke="#134e4a" strokeOpacity="0.5" strokeWidth="1.2">
            <line x1="52" y1="20" x2="52" y2="29" />
            <line x1="60" y1="20" x2="60" y2="29" />
            <line x1="68" y1="20" x2="68" y2="29" />
          </g>

          <Face mood={shown} />
        </g>

        {/* splash */}
        <g className="b-splash" fill="#7dd3fc">
          <path className="d1" d="M60 4 c2 3 3 4.5 3 6 a3 3 0 0 1 -6 0 c0 -1.5 1 -3 3 -6z" />
          <path className="d2" d="M60 4 c1.6 2.4 2.4 3.6 2.4 4.8 a2.4 2.4 0 0 1 -4.8 0 c0 -1.2 .8 -2.4 2.4 -4.8z" />
          <path className="d3" d="M60 4 c1.4 2 2 3 2 4 a2 2 0 0 1 -4 0 c0 -1 .6 -2 2 -4z" />
        </g>

        {/* sparkles (celebration) */}
        <g className="b-sparkles" fill="#a5f3fc">
          <path className="s1" d="M14 52 l2 5 5 2 -5 2 -2 5 -2 -5 -5 -2 5 -2z" />
          <path className="s2" d="M104 40 l1.6 4 4 1.6 -4 1.6 -1.6 4 -1.6 -4 -4 -1.6 4 -1.6z" />
          <path className="s3" d="M108 104 l1.4 3.4 3.4 1.4 -3.4 1.4 -1.4 3.4 -1.4 -3.4 -3.4 -1.4 3.4 -1.4z" />
          <path className="s4" d="M10 116 l1.2 3 3 1.2 -3 1.2 -1.2 3 -1.2 -3 -3 -1.2 3 -1.2z" />
        </g>
      </g>
    </svg>
  );
}

const INK = '#082530';

function Face({ mood }: { mood: Mood }) {
  return (
    <g className="b-face">
      <circle cx="40" cy="140" r="5" fill="#fb7185" opacity="0.28" />
      <circle cx="80" cy="140" r="5" fill="#fb7185" opacity="0.28" />
      <g className="b-eyes">{eyes(mood)}</g>
      {mouth(mood)}
    </g>
  );
}

function openEye(cx: number, h = 11, glint = true, glintY = 0) {
  return (
    <g key={cx}>
      <rect x={cx - 3.6} y={128 - h / 2} width="7.2" height={h} rx="3.6" fill={INK} />
      {glint && <circle cx={cx + 1.2} cy={125 - h / 2 + 3 + glintY} r="1.4" fill="#fff" opacity="0.9" />}
    </g>
  );
}

function arcEye(cx: number, up = true) {
  const d = up ? `M${cx - 4.5} 130 Q${cx} 124 ${cx + 4.5} 130` : `M${cx - 4.5} 127 Q${cx} 132 ${cx + 4.5} 127`;
  return <path key={cx} d={d} fill="none" stroke={INK} strokeWidth="2.6" strokeLinecap="round" />;
}

function eyes(mood: Mood) {
  switch (mood) {
    case 'wink':
      return [openEye(48), arcEye(72)];
    case 'focused':
      return [openEye(48, 7), openEye(72, 7)];
    case 'curious':
      return [openEye(48, 9), openEye(72, 13)];
    case 'calm':
      return [arcEye(48, false), arcEye(72, false)];
    case 'dreamy':
      return [openEye(48, 11, true, -2), openEye(72, 11, true, -2)];
    case 'sleepy':
      return [
        <path key="l" d="M44 129 L52 129" stroke={INK} strokeWidth="2.6" strokeLinecap="round" />,
        <path key="r" d="M68 129 L76 129" stroke={INK} strokeWidth="2.6" strokeLinecap="round" />,
      ];
    case 'celebrate':
      return [arcEye(48), arcEye(72)];
    case 'determined':
      return [
        openEye(48),
        openEye(72),
        <path key="bl" d="M43 119 L52 121" stroke={INK} strokeWidth="2" strokeLinecap="round" />,
        <path key="br" d="M77 119 L68 121" stroke={INK} strokeWidth="2" strokeLinecap="round" />,
      ];
    default:
      return [openEye(48), openEye(72)];
  }
}

function mouth(mood: Mood) {
  const stroke = { fill: 'none', stroke: INK, strokeWidth: 2.6, strokeLinecap: 'round' as const };
  switch (mood) {
    case 'celebrate':
      return <path d="M52 140 Q60 152 68 140 Z" fill={INK} stroke={INK} strokeWidth="1.5" strokeLinejoin="round" />;
    case 'curious':
      return <ellipse cx="60" cy="143" rx="2.8" ry="3.2" fill={INK} />;
    case 'focused':
      return <path d="M55 143 Q60 145.5 65 143" {...stroke} />;
    case 'sleepy':
      return <path d="M56 144 L64 144" {...stroke} />;
    case 'determined':
      return <path d="M54 141 Q60 147 66 141" {...stroke} />;
    default:
      return <path d="M53.5 141 Q60 148 66.5 141" {...stroke} />;
  }
}
