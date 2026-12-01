import { useEffect, useMemo, useRef, useState } from 'react';
import { Bottle, type BottleAnim, type Mood } from '../../components/Bottle';
import { ProgressRing } from '../../components/ProgressRing';
import { Button, Icon } from '../../components/ui';
import { api, formatMl, type Snapshot } from '../../shared/api';
import { useNow } from '../useAqua';

interface Props {
  snap: Snapshot;
  run: (p: Promise<Snapshot>) => Promise<Snapshot | null>;
  celebrateKey: number;
}

function greeting(hour: number, pct: number, goal: boolean): { title: string; line: string } {
  const title = hour < 5 ? 'Up late?' : hour < 12 ? 'Good morning' : hour < 18 ? 'Good afternoon' : 'Good evening';
  let line: string;
  if (goal) line = "You've reached today's goal. I'm one very content bottle.";
  else if (pct === 0) line = hour < 12 ? 'Fresh day, empty log. A glass of water is a lovely way to start.' : 'Nothing logged yet today. Whenever you are ready.';
  else if (pct < 0.35) line = 'Nice start. Steady sips will get you there.';
  else if (pct < 0.7) line = "You're making good progress. Keep the rhythm going.";
  else line = 'Almost there. Just a few more sips.';
  return { title, line };
}

function countdown(ms: number): string {
  if (ms <= 0) return 'any moment';
  const m = Math.round(ms / 60000);
  if (m < 1) return 'under a minute';
  if (m < 60) return `${m} min`;
  const h = Math.floor(m / 60);
  return `${h} h ${m % 60} min`;
}

const STATUS_TEXT: Record<string, string> = {
  waitingForUser: "Waiting until you're back at your desk",
  busy: 'Holding off while you are in full screen',
  outsideHours: 'Resting outside your reminder hours',
};

export function Home({ snap, run, celebrateKey }: Props) {
  const now = useNow(15000);
  const { today, settings } = snap;
  const pct = Math.min(1, today.totalMl / Math.max(1, today.goalMl));
  const reached = today.totalMl >= today.goalMl;
  const hour = new Date(now).getHours();
  const g = greeting(hour, pct, reached);
  const [anim, setAnim] = useState<{ a: BottleAnim; k: number }>({ a: 'enter', k: 0 });
  const [custom, setCustom] = useState('');
  const [flash, setFlash] = useState<string | null>(null);
  const flashTimer = useRef<number>(undefined);
  const firstCelebrate = useRef(celebrateKey);

  useEffect(() => {
    if (celebrateKey !== firstCelebrate.current) setAnim((x) => ({ a: 'celebrate', k: x.k + 1 }));
  }, [celebrateKey]);

  const mood: Mood = snap.paused ? 'sleepy' : reached ? 'celebrate' : pct === 0 ? 'curious' : 'happy';

  const say = (msg: string) => {
    setFlash(msg);
    window.clearTimeout(flashTimer.current);
    flashTimer.current = window.setTimeout(() => setFlash(null), 2600);
  };

  const add = async (ml: number) => {
    const s = await run(api.addWater(ml, 'dashboard'));
    if (s) {
      const hit = today.totalMl < s.today.goalMl && s.today.totalMl >= s.today.goalMl;
      if (!hit) setAnim((x) => ({ a: 'drink', k: x.k + 1 }));
      say(`+${ml} ml recorded`);
    }
  };

  const addCustom = () => {
    const ml = Math.round(Number(custom));
    if (!Number.isFinite(ml) || ml < 1 || ml > 3000) {
      say('Enter an amount between 1 and 3000 ml');
      return;
    }
    setCustom('');
    add(ml);
  };

  const next = snap.nextDue ? new Date(snap.nextDue) : null;
  const nextText = useMemo(() => {
    if (snap.paused) return 'Reminders are paused';
    if (STATUS_TEXT[snap.status] && snap.status !== 'outsideHours') return STATUS_TEXT[snap.status];
    if (!next) return 'Planning the next reminder…';
    const sameDay = next.toDateString() === new Date(now).toDateString();
    const at = next.toLocaleTimeString([], { hour: '2-digit', minute: '2-digit' });
    if (sameDay) return `in ${countdown(next.getTime() - now)} · ${at}`;
    const tomorrow = new Date(now + 86400000).toDateString() === next.toDateString();
    return `${tomorrow ? 'Tomorrow' : next.toLocaleDateString([], { weekday: 'long' })} at ${at}`;
  }, [snap.paused, snap.status, next, now]);

  const entries = [...today.entries].reverse();

  return (
    <div className="page home">
      <section className="hero">
        <div className="hero-glow" aria-hidden />
        <div className="hero-bottle">
          <Bottle fill={pct} mood={mood} anim={anim.a} animKey={anim.k} size={112} />
        </div>
        <div className="hero-text">
          <h1>{g.title}</h1>
          <p>{g.line}</p>
          <div className="hero-actions">
            <Button variant="ghost" small onClick={() => api.preview()}>
              {Icon.bell} Preview a reminder
            </Button>
          </div>
        </div>
        <ProgressRing value={pct} size={176} stroke={11}>
          <div className="ring-value-text tabular">{formatMl(today.totalMl)}</div>
          <div className="ring-sub tabular">of {formatMl(today.goalMl)}</div>
          <div className="ring-pct tabular">{Math.round(pct * 100)}%</div>
        </ProgressRing>
      </section>

      <div className="grid-2">
        <section className="card">
          <div className="card-head">
            <h2>Log a drink</h2>
            {flash && <span className="flash">{flash}</span>}
          </div>
          <div className="quick-add">
            {[150, 250, 500].map((ml) => (
              <button key={ml} className="qa-btn" onClick={() => add(ml)}>
                <span className="qa-plus">+</span>
                <span className="tabular">{ml}</span>
                <small>ml</small>
              </button>
            ))}
          </div>
          <div className="custom-add">
            <input
              type="number"
              min={1}
              max={3000}
              inputMode="numeric"
              placeholder="Custom amount"
              value={custom}
              onChange={(e) => setCustom(e.target.value)}
              onKeyDown={(e) => e.key === 'Enter' && addCustom()}
              aria-label="Custom amount in millilitres"
            />
            <span className="custom-unit">ml</span>
            <Button variant="primary" small onClick={addCustom} disabled={!custom}>
              Add
            </Button>
          </div>
        </section>

        <section className="card">
          <div className="card-head">
            <h2>Next reminder</h2>
            <span className={`chip-status ${snap.paused ? 'is-paused' : ''}`}>
              {snap.paused ? 'Paused' : snap.status === 'snoozed' ? 'Snoozed' : 'Active'}
            </span>
          </div>
          <div className="next-time">{nextText}</div>
          <div className="next-sub">
            Every {settings.intervalMin} min between {settings.startTime} and {settings.endTime}
          </div>
          <div className="next-actions">
            {snap.paused ? (
              <Button variant="primary" small onClick={() => run(api.setPaused(false))}>
                {Icon.play} Resume
              </Button>
            ) : (
              <Button small onClick={() => run(api.setPaused(true))}>
                {Icon.pause} Pause
              </Button>
            )}
            <div className="snooze-group" role="group" aria-label="Snooze">
              <span>Snooze</span>
              {[10, 30, 60].map((m) => (
                <button key={m} onClick={() => run(api.snooze(m)).then((s) => s && say(`Snoozed for ${m} minutes`))}>
                  {m}m
                </button>
              ))}
            </div>
          </div>
        </section>
      </div>

      <section className="card">
        <div className="card-head">
          <h2>
            Today <span className="muted tabular">· {today.count} {today.count === 1 ? 'drink' : 'drinks'}</span>
          </h2>
          {entries.length > 0 && (
            <Button variant="ghost" small onClick={() => run(api.undoLast())} title="Remove the most recent entry">
              {Icon.undo} Undo last
            </Button>
          )}
        </div>
        {entries.length === 0 ? (
          <div className="empty">Your drinks will appear here.</div>
        ) : (
          <ul className="log">
            {entries.map((e) => (
              <li key={e.id}>
                <span className="log-dot" />
                <span className="log-time tabular">
                  {new Date(e.ts).toLocaleTimeString([], { hour: '2-digit', minute: '2-digit' })}
                </span>
                <span className="log-ml tabular">{e.ml} ml</span>
                <span className="log-src">{e.source === 'reminder' ? 'from a reminder' : ''}</span>
                <button className="log-del" onClick={() => run(api.deleteEntry(e.id))} aria-label={`Delete ${e.ml} ml entry`}>
                  {Icon.x}
                </button>
              </li>
            ))}
          </ul>
        )}
      </section>
    </div>
  );
}
