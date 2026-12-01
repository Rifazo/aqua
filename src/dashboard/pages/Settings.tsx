import { useEffect, useRef, useState } from 'react';
import { Button, Icon, Row, Section, Segmented, Stepper, TimeField, Toggle } from '../../components/ui';
import { api, errorText, type Personality, type Settings, type Snapshot, type VoiceInfo } from '../../shared/api';

interface Props {
  snap: Snapshot;
  run: (p: Promise<Snapshot>) => Promise<Snapshot | null>;
}

const PERSONALITIES: { value: Personality; label: string; hint: string }[] = [
  { value: 'balanced', label: 'Balanced', hint: 'A bit of everything' },
  { value: 'playful', label: 'Playful', hint: 'Jokes and AI banter' },
  { value: 'gentle', label: 'Gentle', hint: 'Warm and caring' },
  { value: 'focused', label: 'Focused', hint: 'Short and to the point' },
];

export function SettingsPage({ snap, run }: Props) {
  const [s, setS] = useState<Settings>(snap.settings);
  const [saved, setSaved] = useState<'idle' | 'saving' | 'saved' | 'error'>('idle');
  const [voices, setVoices] = useState<VoiceInfo[] | null>(null);
  const [confirmReset, setConfirmReset] = useState(false);
  const [note, setNote] = useState<string | null>(null);
  const timer = useRef<number>(undefined);
  const dirty = useRef(false);

  // Follow outside changes (tray, other windows) unless the user is mid-edit.
  useEffect(() => {
    if (!dirty.current) setS(snap.settings);
  }, [snap.settings]);

  useEffect(() => {
    api.listVoices().then(setVoices).catch(() => setVoices([]));
  }, []);

  const update = <K extends keyof Settings>(key: K, value: Settings[K]) => {
    const next = { ...s, [key]: value };
    setS(next);
    dirty.current = true;
    setSaved('saving');
    window.clearTimeout(timer.current);
    timer.current = window.setTimeout(async () => {
      try {
        await api.updateSettings(next);
        setSaved('saved');
      } catch (e) {
        setSaved('error');
        setNote(errorText(e));
      } finally {
        dirty.current = false;
      }
    }, 350);
  };

  const gainPct = Math.round(Math.pow(10, s.voiceGainDb / 20) * 100);
  const audioOff = !s.audioEnabled;

  return (
    <div className="page settings">
      <div className="page-head">
        <div>
          <h1>Settings</h1>
          <p className="muted">Changes are saved automatically.</p>
        </div>
        <span className={`save-state save-${saved}`} aria-live="polite">
          {saved === 'saving' ? 'Saving…' : saved === 'saved' ? 'Saved' : saved === 'error' ? 'Not saved' : ''}
        </span>
      </div>
      {note && (
        <div className="banner banner-error" role="alert">
          <span>{note}</span>
          <button onClick={() => setNote(null)} aria-label="Dismiss">
            {Icon.x}
          </button>
        </div>
      )}

      <Section title="General">
        <Row title="Start with Windows" hint="AQUA starts quietly in the tray when you sign in.">
          <Toggle label="Start with Windows" checked={s.autostart} onChange={(v) => update('autostart', v)} />
        </Row>
        <Row title="Personality" hint={PERSONALITIES.find((p) => p.value === s.personality)?.hint}>
          <Segmented
            label="Personality"
            value={s.personality}
            onChange={(v) => update('personality', v)}
            options={PERSONALITIES.map(({ value, label }) => ({ value, label }))}
          />
        </Row>
        <Row title="Minimal mode" hint="A smaller, quieter reminder card.">
          <Toggle label="Minimal mode" checked={s.minimalMode} onChange={(v) => update('minimalMode', v)} />
        </Row>
        <Row title="Show reminders on" hint="Bottom-right corner, just above the taskbar.">
          <Segmented
            label="Monitor"
            value={s.monitor}
            onChange={(v) => update('monitor', v)}
            options={[
              { value: 'primary', label: 'Main display' },
              { value: 'cursor', label: 'Display with mouse' },
            ]}
          />
        </Row>
      </Section>

      <Section title="Reminder schedule">
        <Row title="Active hours" hint="Reminders only appear in this window.">
          <div className="row-gap">
            <TimeField label="Start time" value={s.startTime} onChange={(v) => update('startTime', v)} />
            <span className="muted">to</span>
            <TimeField label="End time" value={s.endTime} onChange={(v) => update('endTime', v)} />
          </div>
        </Row>
        <Row title="Remind me every">
          <Stepper label="Interval" value={s.intervalMin} min={10} max={240} step={5} unit="min" onChange={(v) => update('intervalMin', v)} />
        </Row>
        <Row title="Natural variation" hint="Shifts each reminder by up to this much, so they never feel mechanical.">
          <Stepper
            label="Variation"
            value={s.jitterMin}
            min={0}
            max={Math.min(20, Math.floor(s.intervalMin / 3))}
            step={1}
            unit="min"
            onChange={(v) => update('jitterMin', v)}
          />
        </Row>
        <Row title="Keep reminders on screen for" hint="Hovering a reminder keeps it open.">
          <Stepper label="Duration" value={s.notificationDurationS} min={5} max={120} step={5} unit="s" onChange={(v) => update('notificationDurationS', v)} />
        </Row>
        <Row title="Try it">
          <Button small onClick={() => api.preview()}>
            {Icon.bell} Preview a reminder
          </Button>
        </Row>
      </Section>

      <Section title="Smart scheduling">
        <Row title="Wait while I'm away" hint="If the PC is idle, the reminder waits and appears shortly after you return.">
          <Toggle label="Wait while away" checked={s.smartIdle} onChange={(v) => update('smartIdle', v)} />
        </Row>
        <Row title="Away after" disabled={!s.smartIdle}>
          <Stepper label="Idle threshold" value={s.idleThresholdMin} min={1} max={60} step={1} unit="min" onChange={(v) => update('idleThresholdMin', v)} />
        </Row>
        <Row title="Don't interrupt full screen" hint="Holds reminders during games, videos and presentations.">
          <Toggle label="Respect full screen" checked={s.respectFullscreen} onChange={(v) => update('respectFullscreen', v)} />
        </Row>
      </Section>

      <Section title="Quiet hours">
        <Row title="Quiet hours" hint="For meetings, lunch or focus time.">
          <Toggle label="Quiet hours" checked={s.quietEnabled} onChange={(v) => update('quietEnabled', v)} />
        </Row>
        <Row title="From" disabled={!s.quietEnabled}>
          <div className="row-gap">
            <TimeField label="Quiet start" value={s.quietStart} onChange={(v) => update('quietStart', v)} />
            <span className="muted">to</span>
            <TimeField label="Quiet end" value={s.quietEnd} onChange={(v) => update('quietEnd', v)} />
          </div>
        </Row>
        <Row title="During quiet hours" disabled={!s.quietEnabled}>
          <Segmented
            label="Quiet mode"
            value={s.quietMode}
            onChange={(v) => update('quietMode', v)}
            options={[
              { value: 'silent', label: 'Show silently' },
              { value: 'skip', label: 'No reminders' },
            ]}
          />
        </Row>
      </Section>

      <Section title="Voice and sound">
        <Row title="Sound" hint="Master switch for AQUA's voice and chime.">
          <Toggle label="Sound" checked={s.audioEnabled} onChange={(v) => update('audioEnabled', v)} />
        </Row>
        <Row title="Speak reminders" disabled={audioOff}>
          <Toggle label="Speak reminders" checked={s.voiceEnabled} onChange={(v) => update('voiceEnabled', v)} disabled={audioOff} />
        </Row>
        <Row title="Water chime" hint="A soft bloop when AQUA appears." disabled={audioOff}>
          <Toggle label="Water chime" checked={s.chimeEnabled} onChange={(v) => update('chimeEnabled', v)} disabled={audioOff} />
        </Row>
        <Row
          title="Voice"
          disabled={audioOff || !s.voiceEnabled}
          hint={voices?.find((v) => v.id === s.voiceId)?.detail ?? (voices ? 'This voice is not installed; a Windows voice will be used.' : 'Loading voices…')}
        >
          <select className="ui-select" value={s.voiceId} onChange={(e) => update('voiceId', e.target.value)} aria-label="Voice">
            {voices && !voices.some((v) => v.id === s.voiceId) && <option value={s.voiceId}>{s.voiceId}</option>}
            {voices?.some((v) => v.engine === 'piper') && (
              <optgroup label="Neural (offline)">
                {voices.filter((v) => v.engine === 'piper').map((v) => (
                  <option key={v.id} value={v.id}>{v.label}</option>
                ))}
              </optgroup>
            )}
            {voices?.some((v) => v.engine === 'windows') && (
              <optgroup label="Windows voices">
                {voices.filter((v) => v.engine === 'windows').map((v) => (
                  <option key={v.id} value={v.id}>{v.label}</option>
                ))}
              </optgroup>
            )}
          </select>
        </Row>
        <Row
          title="Voice volume"
          hint={`${s.voiceGainDb.toFixed(0)} dB (about ${gainPct}% of normal). Only AQUA gets quieter; your Windows volume is untouched.`}
          disabled={audioOff}
        >
          <div className="row-gap">
            <input
              className="ui-range"
              type="range"
              min={-24}
              max={0}
              step={1}
              value={s.voiceGainDb}
              onChange={(e) => update('voiceGainDb', Number(e.target.value))}
              aria-label="Voice volume in decibels"
            />
          </div>
        </Row>
        <Row title="Speaking speed" disabled={audioOff || !s.voiceEnabled}>
          <Segmented
            label="Speaking speed"
            value={Math.round(s.speechRate * 100) / 100}
            onChange={(v) => update('speechRate', v)}
            options={[
              { value: 0.85, label: 'Relaxed' },
              { value: 1, label: 'Normal' },
              { value: 1.15, label: 'Brisk' },
            ]}
          />
        </Row>
        <Row title="Test" hint={snap.voiceError ? `Last voice problem: ${snap.voiceError}` : undefined}>
          <div className="row-gap">
            <Button small onClick={() => api.testVoice(s.voiceId, s.voiceGainDb, s.speechRate)} disabled={audioOff}>
              {Icon.speaker} Play sample
            </Button>
            <Button small variant="ghost" onClick={() => api.stopVoice()}>
              Stop
            </Button>
          </div>
        </Row>
      </Section>

      <Section title="Hydration">
        <Row
          title="Daily target"
          hint="A personal target you can adjust. It is not medical advice; needs vary with body, activity and climate."
        >
          <Stepper label="Daily target" value={s.dailyGoalMl} min={250} max={10000} step={250} unit="ml" onChange={(v) => update('dailyGoalMl', v)} />
        </Row>
      </Section>

      <Section title="Data">
        <Row title="Export history" hint="Saves a CSV of every recorded drink.">
          <Button small onClick={() => api.exportHistory().then((p) => setNote(`Exported to ${p}`)).catch((e) => setNote(errorText(e)))}>
            Export CSV
          </Button>
        </Row>
        <Row title="Data and logs" hint={snap.dataDir}>
          <div className="row-gap">
            <Button small variant="ghost" onClick={() => api.openDataFolder()}>
              Data folder
            </Button>
            <Button small variant="ghost" onClick={() => api.openLogFolder()}>
              Logs
            </Button>
          </div>
        </Row>
        <Row title="Reset statistics" hint="Deletes all recorded drinks. Settings are kept.">
          {confirmReset ? (
            <div className="row-gap">
              <Button small variant="danger" onClick={() => run(api.resetStatistics()).then(() => setConfirmReset(false))}>
                Delete all
              </Button>
              <Button small variant="ghost" onClick={() => setConfirmReset(false)}>
                Cancel
              </Button>
            </div>
          ) : (
            <Button small variant="ghost" onClick={() => setConfirmReset(true)}>
              Reset…
            </Button>
          )}
        </Row>
      </Section>

      <div className="about">
        AQUA {snap.version} · {snap.messageCount} things to say · voice{' '}
        {snap.neuralVoice ? 'Piper neural (offline)' : 'Windows speech'} · no data leaves this PC
      </div>
    </div>
  );
}
