// MultiHear-authored portions: GPL-3.0-only with the permission in LICENSE-EXCEPTION.md.
import { invoke, isTauri } from '@tauri-apps/api/core';
import type { Language } from './i18n';

export const qualities = ['ultra', 'high', 'balanced', 'low', 'off'] as const;
export type VisualQuality = (typeof qualities)[number];

export interface Preferences {
  language: Language;
  theme: 'system' | 'light' | 'dark';
  reduceMotion: boolean;
  visualQuality: VisualQuality;
  ambientMotion: boolean;
  reduceTransparency: boolean;
  batterySaver: boolean;
  closeToTray: boolean;
  preferredOutputId: string | null;
  preferredInputId: string | null;
  fallbackOutputId: string | null;
  autoCheckUpdates: boolean;
  autoDownloadUpdates: boolean;
  autoInstallUpdates: boolean;
  updateChannel: 'stable' | 'beta';
  skippedUpdate: string | null;
  onboardingVersion: number;
  onboardingPage: number;
  onboardingSkipped: boolean;
  lastSeenVersion: string | null;
  startInTray: boolean;
}

export const defaultPreferences: Preferences = {
  language: 'system', theme: 'system', reduceMotion: false,
  visualQuality: 'high', ambientMotion: true, reduceTransparency: false, batterySaver: true, closeToTray: false,
  preferredOutputId: null, fallbackOutputId: null, preferredInputId: null,
  autoCheckUpdates: true, autoDownloadUpdates: false, autoInstallUpdates: false,
  updateChannel: 'beta', skippedUpdate: null, onboardingVersion: 0, onboardingPage: 0,
  onboardingSkipped: false, lastSeenVersion: null, startInTray: true,
};

interface LoadedPreferences {
  preferences: Preferences;
  recovered: boolean;
  legacy: boolean;
}

export interface UpdateView {
  stage: 'updateUnchecked' | 'updateUnconfigured' | 'updateChecking' | 'updateAvailable' | 'updateCurrent'
    | 'updateConnectionError' | 'updateNoStable' | 'updatePortable' | 'updateUnable' | 'updateManifestError' | 'updateSignatureError' | 'updateBusy' | 'updateDownloading'
    | 'updateCancelled' | 'updateFailed' | 'updateVerifying' | 'updateReady' | 'updateAudioBusy' | 'updateInstalling' | 'updateSkipped';
  channel: Preferences['updateChannel'];
  configured: boolean;
  portable?: boolean;
  repository?: string;
  lastCheck?: number;
  release?: { version: string; title: string; notes: string; date?: string; size?: number };
  received: number;
  total?: number;
}

export const emptyUpdate: UpdateView = { stage: 'updateUnconfigured', channel: 'stable', configured: false, received: 0 };
export const updateStatus = () => invoke<UpdateView>('update_status');
export const checkUpdate = (manual: boolean) => invoke<UpdateView>('check_update', { manual });
export const downloadUpdate = () => invoke<UpdateView>('download_update');
export const cancelUpdate = () => invoke<void>('cancel_update');
export const installUpdate = (disconnectSources = false) => invoke<UpdateView>('install_update', { disconnectSources });
export const openUpdateRepository = () => invoke<void>('open_update_repository');
export const takeUpdateIntent = () => invoke<boolean>('take_update_intent');

export interface ProbeError {
  stage: string;
  code: number | null;
}

export type DeviceState = 'available' | 'connecting' | 'connected' | 'reconnecting' | 'disconnected' | 'error';
export interface DevicePolicy { trusted: boolean; autoConnect: boolean }
export interface Device {
  id: string;
  name: string;
  paired: boolean | null;
  available: boolean;
  state: DeviceState;
  policy: DevicePolicy;
  error: ProbeError | null;
}

export type AgentAction =
  | { type: 'connect' | 'disconnect'; id: string }
  | { type: 'setPolicy'; id: string; policy: DevicePolicy }
  | { type: 'refresh' | 'disconnectAll' };

export interface Snapshot {
  epoch: string;
  revision: number;
  scanning: boolean;
  devices: Device[];
  connected: number;
  output: string | null;
  defaultOutputId?: string | null;
  renderEndpoints?: { id: string; name: string }[] | null;
  audioInput?: { defaultId: string | null; endpoints: { id: string; name: string }[] | null; error: ProbeError | null } | null;
  discoveryError: ProbeError | null;
  outputError: ProbeError | null;
  diagnostics: { time: number; event: string; code: number | null }[];
}

export async function inspectAudio(epoch = '', revision = 0) {
  if (!isTauri()) throw { stage: 'desktop', code: null } satisfies ProbeError;
  return invoke<Snapshot>('agent_snapshot', { epoch, revision });
}

export const agentAction = (action: AgentAction) => invoke<void>('agent_action', { action });
export const startupEnabled = () => invoke<boolean>('startup_enabled');
export const openWindowsBluetoothSettings = () => invoke<void>('open_windows_bluetooth_settings');
export const setPhoneOutput = (id: string | null) => invoke<void>('set_phone_output', { id });
export const setStartup = (enabled: boolean) => invoke<void>('set_startup', { enabled });
export const updateTray = (language: string, connected: number) =>
  invoke<void>('update_tray', { language, connected });
export const exportDiagnostics = () => invoke<string>('export_diagnostics');
export const loadPreferences = () => invoke<LoadedPreferences>('load_preferences');
export const checkBattery = () => isTauri() ? invoke<boolean>('on_battery') : Promise.resolve(false);
export const savePreferences = (preferences: Preferences) =>
  invoke<void>('save_preferences', { preferences });


export interface CaptureInventory {
  defaultId: string | null;
  endpoints: { id: string; name: string }[];
}
export const captureEndpoints = () => invoke<CaptureInventory>('capture_endpoints');
export const outputSignal = (id: string | null) => invoke<{ id: string; name: string; peak: number }>('output_signal', { id });
export const testMicrophone = (id: string | null) => invoke<void>('test_microphone', { id });
export const stopMicrophoneTest = () => invoke<void>('stop_microphone_test');
export const muteMicrophoneTest = (muted: boolean) => invoke<void>('mute_microphone_test', { muted });

export const openPortableRelease = () => invoke<void>('open_portable_release');
