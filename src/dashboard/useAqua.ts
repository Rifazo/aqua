import { useCallback, useEffect, useState } from 'react';
import { api, errorText, events, type Snapshot } from '../shared/api';

/** Live AQUA state for the dashboard: initial fetch + push updates from the core. */
export function useAqua() {
  const [snap, setSnap] = useState<Snapshot | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [celebrateKey, setCelebrateKey] = useState(0);

  useEffect(() => {
    let alive = true;
    api
      .snapshot()
      .then((s) => alive && setSnap(s))
      .catch((e) => setError(errorText(e)));
    const un1 = events.onState((s) => setSnap(s));
    const un2 = events.onCelebrate(() => setCelebrateKey((k) => k + 1));
    // Refresh when the window comes back into view (e.g. after midnight).
    const onVis = () => document.visibilityState === 'visible' && api.snapshot().then(setSnap).catch(() => {});
    document.addEventListener('visibilitychange', onVis);
    return () => {
      alive = false;
      un1.then((f) => f());
      un2.then((f) => f());
      document.removeEventListener('visibilitychange', onVis);
    };
  }, []);

  const run = useCallback(async (p: Promise<Snapshot>) => {
    try {
      const s = await p;
      setSnap(s);
      setError(null);
      return s;
    } catch (e) {
      setError(errorText(e));
      return null;
    }
  }, []);

  return { snap, error, setError, run, celebrateKey };
}

/** Re-render every `ms` (for countdowns). */
export function useNow(ms = 1000) {
  const [now, setNow] = useState(Date.now());
  useEffect(() => {
    const t = window.setInterval(() => setNow(Date.now()), ms);
    return () => window.clearInterval(t);
  }, [ms]);
  return now;
}
