import { useCallback, useEffect, useRef, useState } from 'react';
import { Bottle, moodFor, type BottleAnim } from '../components/Bottle';
import { api, events, formatMl, type NotificationPayload } from '../shared/api';

type Phase = 'hidden' | 'in' | 'out';

const THANKS = ['Lovely.', 'Nice one.', 'Refreshing.', 'Perfect.', 'Splendid.', 'Ahh, better.'];

export function Notification() {
  const [p, setP] = useState<NotificationPayload | null>(null);
  const [phase, setPhase] = useState<Phase>('hidden');
  const [anim, setAnim] = useState<{ a: BottleAnim; k: number }>({ a: 'enter', k: 0 });
  const [todayMl, setTodayMl] = useState(0);
  const [feedback, setFeedback] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const [hover, setHover] = useState(false);
  const remaining = useRef(0);
  const closing = useRef(false);
  const idRef = useRef(0);

  const show = useCallback((payload: NotificationPayload) => {
    idRef.current = payload.id;
    closing.current = false;
    remaining.current = payload.durationS * 1000;
    setP(payload);
    setTodayMl(payload.todayMl);
    setFeedback(null);
    setBusy(false);
    setAnim((x) => ({ a: payload.kind === 'celebration' ? 'celebrate' : 'enter', k: x.k + 1 }));
    requestAnimationFrame(() => setPhase('in'));
  }, []);

  const close = useCallback(() => {
    if (closing.current) return;
    closing.current = true;
    setPhase('out');
    const id = idRef.current;
    window.setTimeout(() => api.notificationClosed(id).catch(() => window.close()), 380);
  }, []);

  // Load content, and accept replacement content if a newer reminder arrives.
  useEffect(() => {
    api.getNotification().then((n) => (n ? show(n) : close())).catch(close);
    const un1 = events.onNotification(show);
    const un2 = events.onState((s) => setTodayMl(s.today.totalMl));
    const onKey = (e: KeyboardEvent) => e.key === 'Escape' && close();
    window.addEventListener('keydown', onKey);
    return () => {
      un1.then((f) => f());
      un2.then((f) => f());
      window.removeEventListener('keydown', onKey);
    };
  }, [show, close]);

  // Auto-dismiss countdown. Hover pauses it while the message is being read;
  // once the user has acted (feedback shown) it closes regardless.
  const held = hover && !feedback;
  useEffect(() => {
    if (phase !== 'in' || held) return;
    let last = performance.now();
    const t = window.setInterval(() => {
      const now = performance.now();
      remaining.current -= now - last;
      last = now;
      if (remaining.current <= 0) {
        window.clearInterval(t);
        close();
      }
    }, 250);
    return () => window.clearInterval(t);
  }, [phase, held, p, feedback, close]);

  const drink = async (ml: number) => {
    if (busy || !p) return;
    setBusy(true);
    try {
      const s = await api.addWater(ml, 'reminder');
      const reached = todayMl < s.today.goalMl && s.today.totalMl >= s.today.goalMl;
      setTodayMl(s.today.totalMl);
      setAnim((x) => ({ a: reached ? 'celebrate' : 'drink', k: x.k + 1 }));
      setFeedback(
        reached
          ? `Goal reached - ${formatMl(s.today.totalMl)} today. Wonderful.`
          : `+${ml} ml. ${THANKS[Math.floor(Math.random() * THANKS.length)]} ${formatMl(s.today.totalMl)} today.`,
      );
      remaining.current = reached ? 4200 : 2600;
    } catch {
      setFeedback('Could not save that. Try again from the dashboard.');
      remaining.current = 3500;
      setBusy(false);
    }
  };

  const snooze = async () => {
    if (!p) return;
    await api.notificationSnooze(10).catch(() => {});
    setFeedback("Got it. I'll check back in 10 minutes.");
    remaining.current = 1800;
    setBusy(true);
  };

  if (!p) return null;
  const goal = p.goalMl || 2000;
  const progress = Math.min(1, todayMl / goal);
  const minimal = p.minimal;

  return (
    <div
      className={`n-stage n-${phase} ${minimal ? 'n-minimal' : ''}`}
      onMouseEnter={() => setHover(true)}
      onMouseLeave={() => setHover(false)}
    >
      <div className="n-card" role="alertdialog" aria-label="AQUA hydration reminder">
        <div className="n-glow" aria-hidden />
        <button
          className="n-bottle"
          title="Open AQUA"
          onClick={() => api.openDashboard().then(close)}
          aria-label="Open the AQUA dashboard"
        >
          <Bottle
            fill={progress}
            mood={feedback ? 'happy' : moodFor(p.category)}
            anim={anim.a}
            animKey={anim.k}
            size={minimal ? 54 : 70}
          />
        </button>

        <div className="n-content">
          {!minimal && (
            <div className="n-eyebrow">
              <span className="n-brand">AQUA</span>
              <span className="n-dot" />
              <span>{p.kind === 'preview' ? 'Preview' : p.greeting}</span>
            </div>
          )}
          <p className="n-text" key={feedback ?? p.id}>
            {feedback ?? p.text}
          </p>

          {!feedback && (
            <div className="n-actions">
              <button className="n-chip n-chip-primary" disabled={busy} onClick={() => drink(150)}>
                +150 ml
              </button>
              <button className="n-chip n-chip-primary" disabled={busy} onClick={() => drink(250)}>
                +250 ml
              </button>
              <button className="n-chip" disabled={busy} onClick={snooze} title="Remind me again in 10 minutes">
                Snooze 10m
              </button>
            </div>
          )}

          {!minimal && (
            <div className="n-progress" aria-label={`${todayMl} of ${goal} ml today`}>
              <div className="n-progress-track">
                <div className="n-progress-fill" style={{ transform: `scaleX(${progress})` }} />
              </div>
              <span className="tabular">
                {formatMl(todayMl)} <span className="n-muted">/ {formatMl(goal)}</span>
              </span>
            </div>
          )}
        </div>

        <button className="n-close" onClick={close} aria-label="Dismiss" title="Dismiss">
          <svg viewBox="0 0 12 12" width="10" height="10">
            <path d="M2 2 L10 10 M10 2 L2 10" stroke="currentColor" strokeWidth="1.6" strokeLinecap="round" />
          </svg>
        </button>

        {!held && phase === 'in' && (
          <div
            className="n-timer"
            key={`${p.id}-${feedback ?? ''}`}
            style={{ animationDuration: `${Math.max(0.2, remaining.current / 1000)}s` }}
          />
        )}
      </div>
    </div>
  );
}
