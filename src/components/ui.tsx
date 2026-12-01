import type { ReactNode } from 'react';

export function Toggle({
  checked,
  onChange,
  label,
  disabled,
}: {
  checked: boolean;
  onChange: (v: boolean) => void;
  label: string;
  disabled?: boolean;
}) {
  return (
    <button
      role="switch"
      aria-checked={checked}
      aria-label={label}
      disabled={disabled}
      className={`ui-toggle ${checked ? 'on' : ''}`}
      onClick={() => onChange(!checked)}
    >
      <span className="ui-toggle-knob" />
    </button>
  );
}

export function Segmented<T extends string | number>({
  value,
  options,
  onChange,
  label,
}: {
  value: T;
  options: { value: T; label: string }[];
  onChange: (v: T) => void;
  label: string;
}) {
  return (
    <div className="ui-seg" role="radiogroup" aria-label={label}>
      {options.map((o) => (
        <button
          key={String(o.value)}
          role="radio"
          aria-checked={o.value === value}
          className={o.value === value ? 'active' : ''}
          onClick={() => onChange(o.value)}
        >
          {o.label}
        </button>
      ))}
    </div>
  );
}

export function Row({
  title,
  hint,
  children,
  disabled,
}: {
  title: string;
  hint?: ReactNode;
  children: ReactNode;
  disabled?: boolean;
}) {
  return (
    <div className={`ui-row ${disabled ? 'is-disabled' : ''}`}>
      <div className="ui-row-text">
        <div className="ui-row-title">{title}</div>
        {hint && <div className="ui-row-hint">{hint}</div>}
      </div>
      <div className="ui-row-control">{children}</div>
    </div>
  );
}

export function Section({ title, icon, children }: { title: string; icon?: ReactNode; children: ReactNode }) {
  return (
    <section className="ui-section">
      <h3 className="ui-section-title">
        {icon}
        {title}
      </h3>
      <div className="ui-card">{children}</div>
    </section>
  );
}

export function Stepper({
  value,
  min,
  max,
  step,
  unit,
  onChange,
  label,
}: {
  value: number;
  min: number;
  max: number;
  step: number;
  unit?: string;
  onChange: (v: number) => void;
  label: string;
}) {
  const set = (v: number) => onChange(Math.max(min, Math.min(max, v)));
  return (
    <div className="ui-stepper" aria-label={label}>
      <button onClick={() => set(value - step)} disabled={value <= min} aria-label={`Decrease ${label}`}>
        <svg viewBox="0 0 12 12" width="10" height="10">
          <path d="M2 6 H10" stroke="currentColor" strokeWidth="1.6" strokeLinecap="round" />
        </svg>
      </button>
      <span className="tabular">
        {value}
        {unit && <small> {unit}</small>}
      </span>
      <button onClick={() => set(value + step)} disabled={value >= max} aria-label={`Increase ${label}`}>
        <svg viewBox="0 0 12 12" width="10" height="10">
          <path d="M2 6 H10 M6 2 V10" stroke="currentColor" strokeWidth="1.6" strokeLinecap="round" />
        </svg>
      </button>
    </div>
  );
}

export function TimeField({ value, onChange, label }: { value: string; onChange: (v: string) => void; label: string }) {
  return (
    <input
      className="ui-time"
      type="time"
      aria-label={label}
      value={value}
      onChange={(e) => e.target.value && onChange(e.target.value)}
    />
  );
}

export function Button({
  children,
  onClick,
  variant = 'default',
  disabled,
  title,
  small,
}: {
  children: ReactNode;
  onClick?: () => void;
  variant?: 'default' | 'primary' | 'ghost' | 'danger';
  disabled?: boolean;
  title?: string;
  small?: boolean;
}) {
  return (
    <button
      className={`ui-btn ui-btn-${variant} ${small ? 'ui-btn-sm' : ''}`}
      onClick={onClick}
      disabled={disabled}
      title={title}
    >
      {children}
    </button>
  );
}

export const Icon = {
  home: (
    <svg viewBox="0 0 20 20" width="18" height="18" fill="none" stroke="currentColor" strokeWidth="1.5">
      <path d="M10 2.8 C12.6 6.4 15.6 9.4 15.6 12.4 a5.6 5.6 0 0 1 -11.2 0 C4.4 9.4 7.4 6.4 10 2.8Z" strokeLinejoin="round" />
    </svg>
  ),
  stats: (
    <svg viewBox="0 0 20 20" width="18" height="18" fill="none" stroke="currentColor" strokeWidth="1.5" strokeLinecap="round">
      <path d="M4 16 V10 M8 16 V5 M12 16 V8 M16 16 V12" />
    </svg>
  ),
  settings: (
    <svg viewBox="0 0 20 20" width="18" height="18" fill="none" stroke="currentColor" strokeWidth="1.5" strokeLinecap="round">
      <path d="M3 6 H11 M15 6 H17 M3 14 H6 M10 14 H17" />
      <circle cx="13" cy="6" r="2" />
      <circle cx="8" cy="14" r="2" />
    </svg>
  ),
  pause: (
    <svg viewBox="0 0 16 16" width="14" height="14" fill="currentColor">
      <rect x="4" y="3" width="2.6" height="10" rx="1" />
      <rect x="9.4" y="3" width="2.6" height="10" rx="1" />
    </svg>
  ),
  play: (
    <svg viewBox="0 0 16 16" width="14" height="14" fill="currentColor">
      <path d="M5 3.2 L12.6 8 L5 12.8Z" />
    </svg>
  ),
  bell: (
    <svg viewBox="0 0 16 16" width="14" height="14" fill="none" stroke="currentColor" strokeWidth="1.4">
      <path d="M4 11 V7.5 a4 4 0 0 1 8 0 V11 l1 1.2 H3Z M6.5 13.6 a1.6 1.6 0 0 0 3 0" strokeLinejoin="round" />
    </svg>
  ),
  undo: (
    <svg viewBox="0 0 16 16" width="13" height="13" fill="none" stroke="currentColor" strokeWidth="1.5" strokeLinecap="round">
      <path d="M5 4 L2.5 6.5 L5 9 M2.8 6.5 H10 a3.5 3.5 0 0 1 0 7 H7" />
    </svg>
  ),
  x: (
    <svg viewBox="0 0 12 12" width="10" height="10">
      <path d="M2.5 2.5 L9.5 9.5 M9.5 2.5 L2.5 9.5" stroke="currentColor" strokeWidth="1.5" strokeLinecap="round" />
    </svg>
  ),
  speaker: (
    <svg viewBox="0 0 16 16" width="14" height="14" fill="none" stroke="currentColor" strokeWidth="1.4" strokeLinecap="round">
      <path d="M2.5 6 H5 L8.5 3 V13 L5 10 H2.5Z" strokeLinejoin="round" />
      <path d="M11 5.5 a3.5 3.5 0 0 1 0 5 M12.8 3.6 a6 6 0 0 1 0 8.8" />
    </svg>
  ),
  flame: (
    <svg viewBox="0 0 16 16" width="14" height="14" fill="none" stroke="currentColor" strokeWidth="1.4">
      <path d="M8 1.8 C9 4.4 12.4 6 12.4 9.6 a4.4 4.4 0 0 1 -8.8 0 C3.6 7.6 5 6.4 5.6 5 C6.4 6.6 7.4 6.8 7.4 6.8 C7.2 5 7.4 3.4 8 1.8Z" strokeLinejoin="round" />
    </svg>
  ),
};
