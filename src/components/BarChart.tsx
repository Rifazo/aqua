import { useMemo, useState } from 'react';
import { formatMl, type DaySummary } from '../shared/api';

/**
 * Daily intake bars with a dashed goal reference line.
 * One series, one hue; values live in the tooltip and axis, never on every bar.
 */
export function BarChart({ data, goal, height = 210 }: { data: DaySummary[]; goal: number; height?: number }) {
  const [hover, setHover] = useState<number | null>(null);
  const width = 640;
  const pad = { top: 14, right: 8, bottom: 26, left: 40 };
  const innerW = width - pad.left - pad.right;
  const innerH = height - pad.top - pad.bottom;

  const max = useMemo(() => {
    const m = Math.max(goal * 1.15, ...data.map((d) => d.totalMl));
    const step = m > 4000 ? 1000 : 500;
    return Math.ceil(m / step) * step;
  }, [data, goal]);
  const ticks = useMemo(() => {
    const step = max > 4000 ? 1000 : 500;
    const out: number[] = [];
    for (let v = 0; v <= max; v += step) out.push(v);
    return out.length > 6 ? out.filter((_, i) => i % 2 === 0) : out;
  }, [max]);

  const n = data.length;
  const slot = innerW / n;
  const barW = Math.max(4, Math.min(28, slot - 2 - slot * 0.32));
  const y = (v: number) => pad.top + innerH - (v / max) * innerH;
  const goalY = y(goal);
  const dense = n > 10;

  const label = (iso: string) => {
    const d = new Date(iso + 'T12:00:00');
    return dense ? String(d.getDate()) : d.toLocaleDateString(undefined, { weekday: 'short' });
  };

  const h = hover != null ? data[hover] : null;

  return (
    <div className="chart">
      <svg viewBox={`0 0 ${width} ${height}`} width="100%" role="img"
        aria-label={`Daily water intake for the last ${n} days, goal ${goal} ml`}>
        {ticks.map((t) => (
          <g key={t}>
            <line x1={pad.left} x2={width - pad.right} y1={y(t)} y2={y(t)} stroke="rgba(255,255,255,0.05)" />
            <text x={pad.left - 8} y={y(t) + 3.5} textAnchor="end" className="chart-axis">
              {t >= 1000 ? `${t / 1000}L` : t}
            </text>
          </g>
        ))}

        {data.map((d, i) => {
          const x = pad.left + i * slot + (slot - barW) / 2;
          const top = y(d.totalMl);
          const hgt = Math.max(0, pad.top + innerH - top);
          const r = Math.min(4, barW / 2, hgt);
          const path =
            hgt <= 0
              ? ''
              : `M${x} ${pad.top + innerH} V${top + r} Q${x} ${top} ${x + r} ${top} H${x + barW - r} Q${x + barW} ${top} ${x + barW} ${top + r} V${pad.top + innerH} Z`;
          const isToday = i === n - 1;
          return (
            <g key={d.date}>
              {path && (
                <path
                  d={path}
                  fill="#22d3ee"
                  opacity={hover == null || hover === i ? (isToday ? 1 : 0.78) : 0.35}
                  className="chart-bar"
                />
              )}
              {hgt <= 0 && (
                <rect x={x} y={pad.top + innerH - 2} width={barW} height={2} rx={1} fill="rgba(255,255,255,0.12)" />
              )}
              {(!dense || i % 3 === (n - 1) % 3) && (
                <text
                  x={x + barW / 2}
                  y={height - 8}
                  textAnchor="middle"
                  className={`chart-axis ${isToday ? 'chart-axis-strong' : ''}`}
                >
                  {isToday && !dense ? 'Today' : label(d.date)}
                </text>
              )}
              {/* generous hit target */}
              <rect
                x={pad.left + i * slot}
                y={pad.top}
                width={slot}
                height={innerH}
                fill="transparent"
                onMouseEnter={() => setHover(i)}
                onMouseLeave={() => setHover(null)}
              />
            </g>
          );
        })}

        <line
          x1={pad.left}
          x2={width - pad.right}
          y1={goalY}
          y2={goalY}
          stroke="rgba(232,237,243,0.55)"
          strokeDasharray="4 4"
          strokeWidth={1.2}
          pointerEvents="none"
        />
        <text x={width - pad.right} y={goalY - 6} textAnchor="end" className="chart-axis chart-axis-strong">
          Goal {formatMl(goal)}
        </text>
        <line x1={pad.left} x2={width - pad.right} y1={pad.top + innerH} y2={pad.top + innerH} stroke="rgba(255,255,255,0.14)" />
      </svg>

      {h && hover != null && (
        <div className="chart-tip" style={{ left: `${((pad.left + hover * slot + slot / 2) / width) * 100}%` }}>
          <div className="chart-tip-date">
            {new Date(h.date + 'T12:00:00').toLocaleDateString(undefined, { weekday: 'long', month: 'short', day: 'numeric' })}
          </div>
          <div className="chart-tip-value tabular">{formatMl(h.totalMl)}</div>
          <div className="chart-tip-sub">
            {h.count} {h.count === 1 ? 'drink' : 'drinks'} · {Math.round((h.totalMl / goal) * 100)}% of goal
          </div>
        </div>
      )}
    </div>
  );
}
