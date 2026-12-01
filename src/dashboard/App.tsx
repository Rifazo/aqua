import { useEffect, useState } from 'react';
import { getCurrentWindow } from '@tauri-apps/api/window';
import { Icon } from '../components/ui';
import { events } from '../shared/api';
import { useAqua } from './useAqua';
import { Home } from './pages/Home';
import { Statistics } from './pages/Statistics';
import { SettingsPage } from './pages/Settings';

type Tab = 'home' | 'stats' | 'settings';

const TABS: { id: Tab; label: string; icon: React.ReactNode }[] = [
  { id: 'home', label: 'Home', icon: Icon.home },
  { id: 'stats', label: 'Statistics', icon: Icon.stats },
  { id: 'settings', label: 'Settings', icon: Icon.settings },
];

function tabFromHash(): Tab {
  const h = window.location.hash.replace('#', '');
  return h === 'settings' || h === 'stats' ? h : 'home';
}

export function App() {
  const [tab, setTab] = useState<Tab>(tabFromHash);
  const aqua = useAqua();
  const win = getCurrentWindow();

  useEffect(() => {
    const un = events.onNavigate((t) => setTab(t === 'settings' || t === 'stats' ? t : 'home'));
    return () => {
      un.then((f) => f());
    };
  }, []);

  return (
    <div className="app">
      <header className="titlebar" data-tauri-drag-region>
        <div className="titlebar-brand" data-tauri-drag-region>
          <img src="/aqua-mark.svg" width="18" height="18" alt="" data-tauri-drag-region />
          <span data-tauri-drag-region>AQUA</span>
        </div>
        <div className="titlebar-controls">
          <button onClick={() => win.minimize()} aria-label="Minimize" title="Minimize">
            <svg viewBox="0 0 12 12" width="10" height="10">
              <path d="M1.5 6 H10.5" stroke="currentColor" strokeWidth="1.2" />
            </svg>
          </button>
          <button className="close" onClick={() => win.close()} aria-label="Close" title="Close (AQUA keeps running in the tray)">
            <svg viewBox="0 0 12 12" width="10" height="10">
              <path d="M2 2 L10 10 M10 2 L2 10" stroke="currentColor" strokeWidth="1.2" />
            </svg>
          </button>
        </div>
      </header>

      <nav className="sidebar" aria-label="Sections">
        {TABS.map((t) => (
          <button
            key={t.id}
            className={`nav-item ${tab === t.id ? 'active' : ''}`}
            onClick={() => setTab(t.id)}
            aria-current={tab === t.id ? 'page' : undefined}
          >
            {t.icon}
            <span>{t.label}</span>
          </button>
        ))}
        <div className="sidebar-foot">
          {aqua.snap && (
            <div className={`status-pill status-${aqua.snap.paused ? 'paused' : 'on'}`}>
              <span className="status-dot" />
              {aqua.snap.paused ? 'Paused' : 'Active'}
            </div>
          )}
          <div className="sidebar-note">Lives in your tray. Closing this window keeps AQUA running.</div>
        </div>
      </nav>

      <main className="content">
        {aqua.error && (
          <div className="banner banner-error" role="alert">
            <span>{aqua.error}</span>
            <button onClick={() => aqua.setError(null)} aria-label="Dismiss">
              {Icon.x}
            </button>
          </div>
        )}
        {!aqua.snap ? (
          <div className="loading">Waking AQUA up…</div>
        ) : tab === 'home' ? (
          <Home snap={aqua.snap} run={aqua.run} celebrateKey={aqua.celebrateKey} />
        ) : tab === 'stats' ? (
          <Statistics snap={aqua.snap} />
        ) : (
          <SettingsPage snap={aqua.snap} run={aqua.run} />
        )}
      </main>
    </div>
  );
}
