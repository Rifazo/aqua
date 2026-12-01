// Typed bridge to the Rust core. Every window talks to AQUA through here.
import { invoke } from '@tauri-apps/api/core';
import { listen, type UnlistenFn } from '@tauri-apps/api/event';

export type Personality = 'balanced' | 'playful' | 'gentle' | 'focused';

export interface Settings {
  autostart: boolean;
  startTime: string;
  endTime: string;
  intervalMin: number;
  jitterMin: number;
  notificationDurationS: number;
  smartIdle: boolean;
  idleThresholdMin: number;
  respectFullscreen: boolean;
  quietEnabled: boolean;
  quietStart: string;
  quietEnd: string;
  quietMode: 'silent' | 'skip';
  audioEnabled: boolean;
  voiceEnabled: boolean;
  chimeEnabled: boolean;
  voiceId: string;
  voiceGainDb: number;
  speechRate: number;
  personality: Personality;
  minimalMode: boolean;
  monitor: 'primary' | 'cursor';
  dailyGoalMl: number;
}

export interface Entry {
  id: number;
  ts: number;
  ml: number;
  source: string;
}

export interface DaySummary {
  date: string;
  totalMl: number;
  count: number;
}

export interface Today {
  date: string;
  totalMl: number;
  goalMl: number;
  count: number;
  entries: Entry[];
}

export interface Stats {
  history: DaySummary[];
  avg7Ml: number;
  avg30Ml: number;
  totalEntries: number;
  trackedDays: number;
  streakDays: number;
  bestDayMl: number;
  goalDays30: number;
}

export type SchedStatus =
  | 'starting'
  | 'scheduled'
  | 'snoozed'
  | 'paused'
  | 'waitingForUser'
  | 'busy'
  | 'outsideHours';

export interface Snapshot {
  settings: Settings;
  paused: boolean;
  snoozeUntil: number | null;
  nextDue: number | null;
  status: SchedStatus;
  today: Today;
  stats: Stats;
  celebratedToday: boolean;
  voiceError: string | null;
  neuralVoice: boolean;
  messageCount: number;
  version: string;
  dataDir: string;
  firstRun: boolean;
}

export interface NotificationPayload {
  id: number;
  kind: 'reminder' | 'preview' | 'celebration';
  greeting: string;
  text: string;
  category: string;
  todayMl: number;
  goalMl: number;
  durationS: number;
  minimal: boolean;
}

export interface VoiceInfo {
  id: string;
  label: string;
  engine: 'piper' | 'windows';
  detail: string;
}

export const api = {
  snapshot: () => invoke<Snapshot>('get_snapshot'),
  addWater: (ml: number, source: string) => invoke<Snapshot>('add_water', { ml, source }),
  undoLast: () => invoke<Snapshot>('undo_last'),
  deleteEntry: (id: number) => invoke<Snapshot>('delete_entry', { id }),
  resetStatistics: () => invoke<Snapshot>('reset_statistics'),
  updateSettings: (settings: Settings) => invoke<Snapshot>('update_settings', { settings }),
  setPaused: (paused: boolean) => invoke<Snapshot>('set_paused', { paused }),
  snooze: (minutes: number) => invoke<Snapshot>('snooze', { minutes }),
  preview: () => invoke<void>('preview_notification'),
  testVoice: (voiceId?: string, gainDb?: number, rate?: number) =>
    invoke<void>('test_voice', { voiceId, gainDb, rate }),
  stopVoice: () => invoke<void>('stop_voice'),
  listVoices: () => invoke<VoiceInfo[]>('list_voices'),
  getNotification: () => invoke<NotificationPayload | null>('get_notification'),
  notificationClosed: (id: number) => invoke<void>('notification_closed', { id }),
  notificationSnooze: (minutes: number) => invoke<void>('notification_snooze', { minutes }),
  openDashboard: (tab?: string) => invoke<void>('open_dashboard', { tab }),
  openDataFolder: () => invoke<void>('open_data_folder'),
  openLogFolder: () => invoke<void>('open_log_folder'),
  exportHistory: () => invoke<string>('export_history'),
};

export const events = {
  onState: (cb: (s: Snapshot) => void): Promise<UnlistenFn> =>
    listen<Snapshot>('aqua://state', (e) => cb(e.payload)),
  onCelebrate: (cb: (totalMl: number) => void): Promise<UnlistenFn> =>
    listen<number>('aqua://celebrate', (e) => cb(e.payload)),
  onNavigate: (cb: (tab: string) => void): Promise<UnlistenFn> =>
    listen<string>('aqua://navigate', (e) => cb(e.payload)),
  onNotification: (cb: (p: NotificationPayload) => void): Promise<UnlistenFn> =>
    listen<NotificationPayload>('aqua://notification', (e) => cb(e.payload)),
};

export function formatMl(ml: number): string {
  return ml >= 1000 ? `${(ml / 1000).toFixed(ml % 1000 === 0 ? 0 : 2).replace(/0$/, '')} L` : `${ml} ml`;
}

export function errorText(e: unknown): string {
  return typeof e === 'string' ? e : e instanceof Error ? e.message : 'Something went wrong.';
}
