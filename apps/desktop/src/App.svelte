<!-- MultiHear-authored portions: GPL-3.0-only with the permission in LICENSE-EXCEPTION.md. -->
<script lang="ts">
  import { onMount, tick } from 'svelte';
  import { Spring } from 'svelte/motion';
  import { isTauri } from '@tauri-apps/api/core';
  import { getCurrentWindow } from '@tauri-apps/api/window';
  import {
    Bluetooth, CircleHelp, Headphones, House, Minus, PanelsTopLeft,
    RefreshCw, Settings2, Smartphone, Square, Stethoscope, X,
  } from '@lucide/svelte';
  import { resolveLanguage, translator } from './i18n';
  import {
    captureEndpoints, outputSignal, testMicrophone, stopMicrophoneTest, muteMicrophoneTest, type CaptureInventory,
    agentAction, checkBattery, defaultPreferences, exportDiagnostics, inspectAudio, loadPreferences,
    qualities, setPhoneOutput, savePreferences, setStartup, startupEnabled, updateTray,
    cancelUpdate, checkUpdate, downloadUpdate, emptyUpdate, installUpdate, openUpdateRepository, openWindowsBluetoothSettings,
    takeUpdateIntent, updateStatus, type AgentAction, type DeviceState, type Preferences, type ProbeError, type Snapshot,
    type UpdateView, type VisualQuality,
  } from './native';
  import { mountGlass } from './glass';
  import { settle } from './motion';
  import Switch from './Switch.svelte';
  import Choice from './Choice.svelte';
  import Intro from './Intro.svelte';
  import UpdatePanel from './UpdatePanel.svelte';
  import notices from '../../../docs/inter-ofl.txt?raw';
  import projectLicense from '../../../LICENSE?raw';
  import projectException from '../../../LICENSE-EXCEPTION.md?raw';
  import { version } from '../package.json';

  const pages = [
    { name: 'home', icon: House },
    { name: 'settings', icon: Settings2 },
    { name: 'diagnostics', icon: Stethoscope },
    { name: 'about', icon: CircleHelp },
  ] as const;
  const languages = [
    { value: 'system', label: 'system' },
    { value: 'en', label: 'english' },
    { value: 'tr', label: 'turkish' },
  ] as const;
  const themes = ['system', 'light', 'dark'] as const;
  const switches = [
    ['ambientMotion', 'ambientMotionDescription'],
    ['reduceMotion', 'reduceMotionDescription'],
    ['reduceTransparency', 'reduceTransparencyDescription'],
    ['batterySaver', 'batterySaverDescription'],
  ] as const;
  const deviceStates = {
    available: 'deviceAvailable', connecting: 'deviceConnecting', connected: 'deviceConnected',
    reconnecting: 'deviceReconnecting', disconnected: 'deviceDisconnected', error: 'deviceError',
  } as const satisfies Record<DeviceState, string>;
  const desktop = isTauri();
  const nativeWindow = desktop ? getCurrentWindow() : null;
  const systemDark = matchMedia('(prefers-color-scheme: dark)');
  const systemMotion = matchMedia('(prefers-reduced-motion: reduce)');
  const forced = matchMedia('(forced-colors: active)');
  const systemTransparency = matchMedia('(prefers-reduced-transparency: reduce)');

  let page = $state<(typeof pages)[number]['name']>(location.hash === '#audio' ? 'settings' : 'home');
  let pageGeneration = $state(0);
  let preferences = $state<Preferences>({ ...defaultPreferences });
  let systemLanguages = $state(navigator.languages);
  let osDark = $state(systemDark.matches);
  let osReducedMotion = $state(systemMotion.matches);
  let osOpaque = $state(forced.matches || systemTransparency.matches);
  let dark = $derived(preferences.theme === 'system' ? osDark : preferences.theme === 'dark');
  let transparent = $derived(!osOpaque && !preferences.reduceTransparency && preferences.visualQuality !== 'off');
  let motion = $derived(!osReducedMotion && !preferences.reduceMotion && preferences.visualQuality !== 'off');
  let language = $derived(resolveLanguage(preferences.language, systemLanguages));
  let t = $derived(translator(language));
  let readyToEdit = $state(!desktop);
  const onboardingSchema = 1;
  let intro = $state<'first' | 'review' | 'new' | null>(desktop ? null : 'first');
  let reviewStep = $state(0);
  let release = $state<UpdateView>(emptyUpdate);
  let updateReview = $state(false);
  let quitError = $state(false);
  let saving = $state(false);
  let preferenceMessage = $state<'settingsRecovered' | 'loadSettings' | 'saveSettings' | null>(null);
  let windowError = $state(false);
  let focused = $state(document.hasFocus());
  let shown = $state(!desktop && !document.hidden);
  let windowQuery = 0;
  let maximized = $state(false);
  let battery = $state(false);
  let shell!: HTMLElement;
  let canvas!: HTMLCanvasElement;
  let nav = $state<HTMLElement>(undefined!);
  let main!: HTMLElement;
  let renderer = $state<ReturnType<typeof mountGlass>>();
  let rendererKind = $state('fallback');
  let outgoing = $state<{ view: typeof page; key: number }>();
  let retirement: Animation | undefined;
  let retirementTimer = 0;
  let visiblePages = $derived([
    ...(outgoing ? [outgoing] : []),
    { view: page, key: pageGeneration },
  ]);
  const capsule = new Spring({ top: 0, height: 36, width: 0 }, settle);
  let navSet = false;

  let snapshot = $state<Snapshot | null>(null);
  let probeError = $state<ProbeError | null>(null);
  let checking = $state(true);
  let devices = $derived(snapshot?.devices ?? []);
  let discoveryError = $derived(snapshot?.discoveryError ?? probeError);
  let outputError = $derived(snapshot?.outputError ?? probeError);
  let output = $derived(snapshot?.output ?? null);
  let inputs = $state<CaptureInventory | null>(null);
  let outputTesting = $state(false);
  let outputTestResult = $state('');
  async function checkOutputSignal() {
    outputTesting = true;
    outputTestResult = '';
    try {
      const result = await outputSignal(null);
      outputTestResult = `${result.name}: ${Math.round(result.peak * 100)}%`;
    } catch (error) { outputTestResult = `${t('outputTestFailed')} ${diagnostic(asError(error, 'outputSignal'))}`; }
    finally { outputTesting = false; }
  }
  let microphoneBusy = $state(false);
  let microphoneMuted = $state(false);
  let microphonePeak = $state(0);
  let microphoneError = $state<ProbeError | null>(null);
  const inputChoices = $derived([
    { value: '', label: t('followWindowsDefault') },
    ...(inputs?.endpoints ?? []).map(endpoint => ({ value: endpoint.id, label: endpoint.name || t('unnamedOutput') })),
    ...(preferences.preferredInputId && !inputs?.endpoints.some(endpoint => endpoint.id === preferences.preferredInputId)
      ? [{ value: preferences.preferredInputId, label: t('outputDeviceUnavailable') }] : []),
  ]);
  async function refreshInputs() {
    try { inputs = await captureEndpoints(); microphoneError = null; }
    catch (error) { microphoneError = asError(error, 'microphoneOpen'); }
  }
  async function runMicrophoneTest() {
    microphoneBusy = true;
    microphoneMuted = false;
    microphoneError = null;
    try { await testMicrophone(preferences.preferredInputId); }
    catch (error) { microphoneError = asError(error, 'microphoneOpen'); }
    finally { microphoneBusy = false; microphonePeak = 0; }
  }
  async function muteLocalTest() {
    const next = !microphoneMuted;
    try { await muteMicrophoneTest(next); microphoneMuted = next; }
    catch (error) { microphoneError = asError(error, 'microphoneOpen'); }
  }
  $effect(() => { if (desktop && microphoneBusy && !shown) void stopMicrophoneTest().catch(() => {}); });

  let renderEndpoints = $derived(snapshot?.renderEndpoints ?? null);
  let routeFailed = $state(false);
  async function chooseOutput(value: string) {
    if (saving || !readyToEdit) return;
    saving = true;
    const id = value || null;
    try {
      await setPhoneOutput(id);
      preferences = { ...preferences, preferredOutputId: id };
      routeFailed = false;
      preferenceMessage = null;
    } catch (error) {
      if (error === 'saveSettings') preferenceMessage = 'saveSettings';
      else routeFailed = true;
    } finally { saving = false; }
  }
  function outputChoices(selection: string | null, exclude?: string | null) {
    const options = [{ value: '', label: t('followWindowsDefault') }];
    for (const endpoint of renderEndpoints ?? []) {
      if (endpoint.id !== exclude) options.push({ value: endpoint.id, label: endpoint.name || t('unnamedOutput') });
    }
    if (selection && !options.some(option => option.value === selection)) {
      options.push({ value: selection, label: t(renderEndpoints ? 'outputDeviceUnavailable' : 'outputListUnavailable') });
    }
    return options;
  }

  let connected = $derived(snapshot?.connected ?? 0);
  let working = $state(false);
  let actionError = $state<ProbeError | null>(null);
  let startup = $state(false);
  let startupBusy = $state(false);
  let exported = $state('');
  let connectedLabel = $derived(t(new Intl.PluralRules(language).select(connected) === 'one' ? 'connectedOne' : 'connectedOther',
    { count: connected.toLocaleString(language) }));
  let receiverLabel: 'receiverChecking' | 'receiverUnavailable' | 'receiverReady' =
    $derived(checking && !snapshot ? 'receiverChecking' : discoveryError ? 'receiverUnavailable' : 'receiverReady');
  let outputLabel = $derived(output === '' ? t('unnamedOutput') :
    output ?? (checking ? t('checking') : outputError ? t('unavailable') : t('noOutput')));
  let sourceLabel = $derived(devices?.length
    ? t(new Intl.PluralRules(language).select(devices.length) === 'one' ? 'sourceCountOne' : 'sourceCountOther',
      { count: devices.length.toLocaleString(language) })
    : checking ? t('checkingSources') : t('sourceCountEmpty'));

  let glassOptions = $derived({
    quality: preferences.visualQuality, dark, ambient: preferences.ambientMotion, motion,
    visible: shown && readyToEdit, inactive: !focused, battery: preferences.batterySaver && battery, solid: !transparent,
  });

  $effect(() => {
    document.documentElement.lang = language;
    document.title = t('product');
    document.documentElement.style.colorScheme = dark ? 'dark' : 'light';
  });

  $effect(() => { renderer?.update(glassOptions); });
  $effect(() => {
    if (!shown || !motion) finishLeavingPages();
  });
  $effect(() => {
    if (desktop) void updateTray(language, connected).catch(() => {});
  });
  $effect(() => {
    const activePage = page;
    const animate = motion;
    if (language) void tick().then(() => moveCapsule(activePage, animate));
  });

  $effect(() => {
    // Keep the optical capsule aligned when the scene clock is stopped.
    if (capsule.current.width) renderer?.moveSelection();
  });

  function moveCapsule(activePage: typeof page, animate: boolean) {
    const item = nav?.querySelector<HTMLElement>(`[data-page="${activePage}"]`);
    if (!item) return;
    void capsule.set({ top: item.offsetTop, height: item.offsetHeight, width: item.offsetWidth },
      { instant: !animate || !navSet });
    navSet = true;
  }

  function diagnostic(error: ProbeError) {
    const key = error.stage === 'initialize' ? 'errorInitialize'
      : error.stage === 'unsupported' ? 'errorUnsupported'
      : error.stage === 'worker' ? 'errorWorker'
      : error.stage === 'defaultOutput' ? 'errorOutput'
      : error.stage === 'desktop' ? 'errorDesktop'
      : error.stage === 'agentUnavailable' ? 'agentUnavailable'
      : error.stage === 'openTimedOut' ? 'openTimedOut'
      : error.stage === 'openDenied' ? 'openDenied'
      : error.stage === 'sourceUnavailable' ? 'sourceUnavailable'
      : error.stage === 'connectionLimit' ? 'connectionLimit'
      : error.stage === 'savePolicy' ? 'savePolicy'
      : error.stage === 'loadPolicy' ? 'loadPolicy'
      : error.stage === 'resumed' ? 'systemResumed'
      : error.stage === 'powerNotification' ? 'powerNotification'
      : error.stage === 'watcherStopped' ? 'watcherStopped'
      : error.stage === 'startupError' ? 'startupError'
      : error.stage === 'bluetoothSettingsFailed' ? 'bluetoothSettingsFailed'
      : error.stage === 'exportError' ? 'exportError'
      : error.stage === 'discover' || error.stage === 'selector' ? 'errorDiscover' : 'operationError';
    const code = error.code === null ? '' : ` (0x${(error.code >>> 0).toString(16).padStart(8, '0').toUpperCase()})`;
    return t(key) + code;
  }

  function asError(error: unknown, stage = 'agentUnavailable'): ProbeError {
    return typeof error === 'object' && error !== null && 'stage' in error && 'code' in error
      ? error as ProbeError : { stage, code: null };
  }

  async function control(action: AgentAction) {
    if (working || !desktop) return;
    working = true;
    actionError = null;
    try {
      await agentAction(action);
    } catch (error) {
      actionError = asError(error);
    } finally {
      working = false;
    }
  }

  async function changeStartup() {
    startupBusy = true;
    actionError = null;
    try {
      await setStartup(!startup);
      startup = !startup;
    } catch {
      actionError = { stage: 'startupError', code: null };
    } finally {
      startupBusy = false;
    }
  }

  async function saveReport() {
    exported = '';
    actionError = null;
    try { exported = await exportDiagnostics(); }
    catch (error) { actionError = asError(error, 'exportError'); }
  }

  function finishLeavingPages() {
    window.clearTimeout(retirementTimer);
    retirement?.cancel();
    retirement = undefined;
    outgoing = undefined;
  }

  function navigate(next: typeof page) {
    if (next !== 'about') updateReview = false;
    if (next !== 'settings' && microphoneBusy) void stopMicrophoneTest().catch(() => {});
    if (next === 'settings' && desktop) void refreshInputs();
    if (page === next) return;
    finishLeavingPages();
    const current = main?.querySelector<HTMLElement>('.page:not([data-leaving])');
    if (current && motion && shown) {
      const style = getComputedStyle(current);
      const start = { opacity: style.opacity, transform: style.transform, filter: style.filter };
      current.style.top = `${-main.scrollTop}px`;
      current.dataset.leaving = '';
      current.inert = true;
      for (const popup of current.querySelectorAll<HTMLElement>(':popover-open')) popup.hidePopover();
      // Outgoing controls stay visible during their fade, but leave the active ID space.
      for (const control of current.querySelectorAll('[id]')) control.removeAttribute('id');
      outgoing = { view: page, key: pageGeneration };
      const animation = current.animate([
        start, { opacity: 0, transform: 'translateY(-3px) scale(.998)', filter: 'blur(1.5px)' },
      ], { duration: 180, easing: 'ease-out', fill: 'both' });
      retirement = animation;
      animation.onfinish = () => {
        if (retirement === animation) finishLeavingPages();
      };
      // A hidden or occluded native WebView can defer the animation's finish event.
      retirementTimer = window.setTimeout(finishLeavingPages, 220);
    }
    page = next;
    pageGeneration++;
    main?.scrollTo({ top: 0, behavior: 'instant' });
  }

  async function changePreferences(change: Partial<Preferences>) {
    if (saving || !readyToEdit) return false;
    const updated = { ...preferences, ...change };
    saving = true;
    try {
      if (desktop) await savePreferences(updated);
      preferences = updated;
      preferenceMessage = null;
      if (change.updateChannel && desktop) release = await updateStatus().catch(() => emptyUpdate);
      return true;
    } catch {
      preferenceMessage = 'saveSettings';
      return false;
    } finally {
      saving = false;
    }
  }

  function reopenIntro() {
    finishLeavingPages();
    updateReview = false;
    reviewStep = 0;
    intro = 'review';
    main?.scrollTo({ top: 0, behavior: 'instant' });
  }

  async function moveIntro(step: number) {
    if (intro === 'first') {
      if (!await changePreferences({ onboardingPage: step })) return;
    } else reviewStep = step;
    main?.scrollTo({ top: 0, behavior: 'instant' });
  }

  async function completeIntro(skipped: boolean) {
    if (intro === 'first' && !await changePreferences({
      onboardingVersion: onboardingSchema, onboardingPage: 0, onboardingSkipped: skipped, lastSeenVersion: version,
    })) return;
    intro = null;
    main?.scrollTo({ top: 0, behavior: 'instant' });
  }

  function installedIsNewer(previous: string) {
    const parse = (input: string) => input.match(/^(\d+)\.(\d+)\.(\d+)(?:-([^+]+))?/);
    const next = parse(version);
    const old = parse(previous);
    if (!next || !old) return false;
    for (const i of [1, 2, 3]) {
      if (next[i] !== old[i]) return Number(next[i]) > Number(old[i]);
    }
    if (!next[4] || !old[4]) return Boolean(old[4] && !next[4]);
    const left = next[4].split('.');
    const right = old[4].split('.');
    for (let i = 0; i < Math.max(left.length, right.length); i++) {
      const a = left[i], b = right[i];
      if (a === b) continue;
      if (!a || !b) return Boolean(a);
      const an = /^\d+$/.test(a), bn = /^\d+$/.test(b);
      return an && bn ? Number(a) > Number(b) : an !== bn ? bn : a > b;
    }
    return false;
  }

  async function requestUpdate(action: 'check' | 'download' | 'install') {
    if (!desktop) return;
    try {
      const next = await (action === 'check' ? checkUpdate(true) : action === 'download' ? downloadUpdate() : installUpdate(release.stage === 'updateAudioBusy'));
      if (next.channel !== preferences.updateChannel) return;
      release = next;
      if (action === 'check' && release.stage === 'updateAvailable' && shown && !intro) updateReview = true;
    } catch (error) {
      release = { ...release, stage: error === 'updateBusy' ? 'updateBusy' : 'updateFailed' };
    }
  }

  async function checkFromTray() {
    if (!desktop || !await takeUpdateIntent().catch(() => false)) return;
    if (!intro) navigate('about');
    await requestUpdate('check');
  }

  async function controlWindow(action: 'minimize' | 'toggleMaximize' | 'close') {
    if (!nativeWindow) return;
    windowError = false;
    const wasShown = shown;
    if (action === 'minimize') {
      windowQuery++;
      shown = false;
    }
    try {
      await nativeWindow[action]();
      if (action === 'toggleMaximize') maximized = await nativeWindow.isMaximized();
    } catch {
      if (action === 'minimize') shown = wasShown && !document.hidden;
      windowError = true;
    }
  }

  onMount(() => {
    renderer = mountGlass(shell, canvas, glassOptions);
    const inspectRenderer = new MutationObserver(() => {
      rendererKind = shell.dataset.renderer ?? 'fallback';
    });
    inspectRenderer.observe(shell, { attributes: true, attributeFilter: ['data-renderer'] });
    let watching = true;
    async function followAgent() {
      while (watching) {
        try {
          const next = await inspectAudio(snapshot?.epoch, snapshot?.revision);
          if (!watching) return;
          if (next.epoch !== snapshot?.epoch || next.revision !== snapshot?.revision) {
            snapshot = next;
            if (next.audioInput) {
              inputs = { defaultId: next.audioInput.defaultId, endpoints: next.audioInput.endpoints ?? [] };
              microphoneError = next.audioInput.error;
            }
          }
          probeError = null;
          checking = next.scanning;
        } catch (error) {
          if (!watching) return;
          snapshot = null;
          probeError = asError(error);
          checking = false;
          if (!desktop) return;
          await new Promise(resolve => setTimeout(resolve, 1800));
        }
      }
    }
    void followAgent();
    if (desktop) {
      void startupEnabled().then(value => { startup = value; }).catch(() => {});
      void loadPreferences().then(async ({ preferences: loaded, recovered, legacy }) => {
        preferences = { ...defaultPreferences, ...loaded };
        if (legacy) {
          preferences = { ...preferences, onboardingVersion: onboardingSchema, lastSeenVersion: version };
          await savePreferences(preferences).catch(() => { preferenceMessage = 'saveSettings'; });
        } else if (preferences.onboardingVersion < onboardingSchema) intro = 'first';
        else if (preferences.lastSeenVersion && installedIsNewer(preferences.lastSeenVersion)) {
          const seen = { ...preferences, lastSeenVersion: version };
          try {
            await savePreferences(seen);
            preferences = seen;
            intro = 'new';
          } catch {
            preferenceMessage = 'saveSettings';
          }
        }
        if (recovered) preferenceMessage = 'settingsRecovered';
      }).catch(() => { preferenceMessage = 'loadSettings'; })
        .finally(() => { readyToEdit = true; void checkFromTray(); });
      void updateStatus().then(value => { release = value; }).catch(() => {});
    }
    const updateWindow = () => {
      focused = document.hasFocus();
      const query = ++windowQuery;
      if (document.hidden || !nativeWindow) {
        shown = !document.hidden;
        return;
      }
      void Promise.all([nativeWindow.isVisible(), nativeWindow.isMinimized(), nativeWindow.isMaximized()])
        .then(([visible, minimized, maximum]) => {
          if (query !== windowQuery || !watching) return;
          shown = !document.hidden && visible && !minimized;
          maximized = maximum;
        }).catch(() => {});
    };
    const power = () => {
      if (shown && preferences.batterySaver) void checkBattery().then(value => { battery = value; }).catch(() => {});
    };
    const system = () => {
      systemLanguages = navigator.languages;
      osDark = systemDark.matches;
      osReducedMotion = systemMotion.matches;
      osOpaque = forced.matches || systemTransparency.matches;
    };
    const media = [systemDark, systemMotion, forced, systemTransparency];
    for (const query of media) query.addEventListener('change', system);
    updateWindow();
    power();
    const poll = window.setInterval(power, 30_000);
    // A Windows minimize can leave the WebView document visible and its viewport unchanged.
    const nativeResize = nativeWindow?.onResized(updateWindow);
    const nativeVisibility = nativeWindow?.listen<boolean>('multihear-native-visibility', ({ payload }) => {
      if (!watching) return;
      if (payload) updateWindow();
      else {
        windowQuery++;
        shown = false;
      }
    });
    const windowSubscriptions = [nativeResize, nativeVisibility,
      nativeWindow?.listen<number>('multihear-microphone-level', ({ payload }) => {
        if (watching && microphoneBusy) microphonePeak = Math.min(1, Math.max(0, payload));
      }),
      nativeWindow?.listen<UpdateView>('multihear-update', ({ payload }) => {
        if (watching && payload.channel === preferences.updateChannel) release = payload;
      }),
      nativeWindow?.listen<boolean>('multihear-route-error', e => { routeFailed = e.payload; }),
      nativeWindow?.listen('multihear-update-intent', () => { if (watching && readyToEdit) void checkFromTray(); }),
      nativeWindow?.listen('multihear-quit-error', () => { if (watching) quitError = true; }),
    ];
    for (const subscription of windowSubscriptions) void subscription?.catch(() => {});
    const events = ['focus', 'blur'] as const;
    for (const event of events) window.addEventListener(event, updateWindow);
    window.addEventListener('focus', power);
    document.addEventListener('visibilitychange', updateWindow);
    window.addEventListener('languagechange', system);
    return () => {
      watching = false;
      if (desktop && microphoneBusy) void stopMicrophoneTest().catch(() => {});
      finishLeavingPages();
      renderer?.dispose();
      inspectRenderer.disconnect();
      window.clearInterval(poll);
      for (const subscription of windowSubscriptions) void subscription?.then(unlisten => unlisten()).catch(() => {});
      for (const query of media) query.removeEventListener('change', system);
      for (const event of events) window.removeEventListener(event, updateWindow);
      window.removeEventListener('focus', power);
      document.removeEventListener('visibilitychange', updateWindow);
      window.removeEventListener('languagechange', system);
    };
  });

  $effect(() => {
    if (!nav) return;
    const resizeNav = new ResizeObserver(() => moveCapsule(page, false));
    resizeNav.observe(nav);
    return () => resizeNav.disconnect();
  });
</script>

{#snippet refreshButton()}
  <button class="action" data-glass="control" onclick={() => control({ type: 'refresh' })} disabled={checking || working || !desktop}>
    <RefreshCw size={14} class={checking ? 'refreshing' : ''} aria-hidden="true" />
    {t(checking ? 'refreshPending' : 'refresh')}
  </button>
{/snippet}

{#snippet outputRow()}
  <div class="list-row" aria-live="polite">
    <span class="row-glyph blue"><Headphones size={17} aria-hidden="true" /></span>
    <div class="row-copy">
      <strong>{t('defaultOutput')}</strong>
      <p>{outputLabel}</p>
    </div>
  </div>
{/snippet}

{#snippet outputPreferences()}
  <div class="glass-group" data-glass="group">
    <div class="setting-row">
      <div class="row-copy"><strong id="preferred-output-label">{t('preferredOutput')}</strong><p>{t('preferredOutputDescription')}</p></div>
      <Choice id="preferred-output" label={t('preferredOutput')} value={preferences.preferredOutputId ?? ''}
        options={outputChoices(preferences.preferredOutputId)} disabled={!desktop || !renderEndpoints || saving || !readyToEdit}
        change={chooseOutput} />
    </div>

    <div class="setting-row">
      <div class="row-copy" aria-live="polite">
        <strong>{t('activeOutput')}</strong><p>{outputLabel}</p>
        {#if routeFailed}<p role="alert">{t('routeFailed')}</p>
        {:else if renderEndpoints && preferences.preferredOutputId && !renderEndpoints.some(d => d.id === preferences.preferredOutputId)}
          <p>{t('preferredOutputUnavailable')}</p>
        {/if}
      </div>
    </div>
    <div class="setting-row">
      <div class="row-copy"><strong>{t('outputTest')}</strong><p>{t('outputTestDescription')}</p>
        {#if outputTestResult}<p role="status">{outputTestResult}</p>{/if}
      </div>
      <button class="action" type="button" disabled={!desktop || outputTesting} onclick={checkOutputSignal}>{t(outputTesting ? 'checking' : 'outputTest')}</button>
    </div>
  </div>
{/snippet}

{#snippet bridge()}
  <figure class="bridge" aria-labelledby="bridge-title" aria-describedby="bridge-desc"
    data-ready={receiverLabel === 'receiverReady' && !!output}>
    <div class="bridge-art" aria-hidden="true">
      <div class="halo"></div>
      <div class="orbit orbit-outer"></div>
      <div class="orbit orbit-inner"></div>
      <div class="bridge-route"></div>
      <div class="bridge-node bridge-source"><Smartphone size={23} strokeWidth={1.55} /></div>
      <div class="bridge-core"><img src="/multihear.svg" width="46" height="46" alt="" /></div>
      <div class="bridge-node bridge-output"><Headphones size={25} strokeWidth={1.55} /></div>
    </div>
    <figcaption>
      <strong id="bridge-title">{t('bridgeTitle')}</strong>
      <p id="bridge-desc">{t('bridgeDescription')}</p>
    </figcaption>
  </figure>
{/snippet}

<div class="shell" bind:this={shell} data-theme={dark ? 'dark' : 'light'} data-motion={motion}
  data-introduction={intro !== null}
  data-opaque={!transparent} data-quality={preferences.visualQuality} data-shown={shown}
  data-ambient={preferences.ambientMotion} data-inactive={!focused || glassOptions.battery} data-maximized={maximized}>
  <div class="ambient" aria-hidden="true"><i></i><i></i><i></i><i></i><i></i></div>
  <canvas class="glass-canvas" bind:this={canvas} aria-hidden="true"></canvas>

  {#if !intro && readyToEdit}<aside class="sidebar" data-glass="frost">
    <div class="brand" data-tauri-drag-region>
      <img src="/multihear.svg" alt="" />
      <div>
        <strong>{t('product')}</strong>
        <p aria-live="polite"><i class:positive={receiverLabel === 'receiverReady'}></i>{t(receiverLabel)}</p>
      </div>
    </div>
    <nav bind:this={nav} aria-label={t('navigation')}>
      <div class="selection" data-glass="capsule" data-sliding aria-hidden="true"
        style:width={`${capsule.current.width}px`} style:height={`${capsule.current.height}px`}
        style:transform={`translate3d(0,${capsule.current.top}px,0) scaleY(${1 + Math.min(.10, Math.abs(capsule.target.top - capsule.current.top) / 700)})`}></div>
      {#each pages as item (item.name)}
        <button data-page={item.name} aria-current={page === item.name ? 'page' : undefined} onclick={() => navigate(item.name)}>
          <item.icon size={17} strokeWidth={1.75} aria-hidden="true" /><span>{t(item.name)}</span>
        </button>
      {/each}
    </nav>
    <div class="sidebar-drag" data-tauri-drag-region></div>
  </aside>{/if}

  <header class="chrome" data-tauri-drag-region>
    {#if desktop}
      <div class="window-actions" data-glass="control">
        <button class="window-button" aria-label={t('minimize')} title={t('minimize')} onclick={() => controlWindow('minimize')}><Minus size={15} /></button>
        <button class="window-button" aria-label={t(maximized ? 'restore' : 'maximize')} title={t(maximized ? 'restore' : 'maximize')} onclick={() => controlWindow('toggleMaximize')}>
          {#if maximized}<PanelsTopLeft size={13} />{:else}<Square size={12} />{/if}
        </button>
        <button class="window-button close" aria-label={t('close')} title={t('close')} onclick={() => controlWindow('close')}><X size={16} /></button>
      </div>
    {/if}
  </header>

  <main bind:this={main}>
    {#if windowError}<p class="notice" role="alert">{t('windowError')}</p>{/if}
    {#if quitError}<p class="notice" role="alert">{t('trayQuitFailed')}</p>{/if}
    {#if actionError}<p class="notice" role="alert">{diagnostic(actionError)}</p>{/if}
    {#if intro}
      {#if preferenceMessage}<p class="notice" role="status">{t(preferenceMessage)}</p>{/if}
      <Intro {t} mode={intro} stage={intro === 'first' ? preferences.onboardingPage : reviewStep}
        motion={motion && shown} {saving} {desktop} {devices} busy={working || startupBusy} configured={release.configured}
        settings={preferences} {startup} move={moveIntro} complete={completeIntro}
        pair={() => void openWindowsBluetoothSettings().catch(() => { actionError = asError(null, 'bluetoothSettingsFailed'); })}
        connect={device => control({ type: 'connect', id: device.id })}
        trust={device => control({ type: 'setPolicy', id: device.id, policy: { trusted: true, autoConnect: !device.policy.autoConnect } })}
        {changeStartup} save={changePreferences} />
    {:else if readyToEdit}
    <div class="page-stack">
    {#each visiblePages as { view, key } (key)}
      <div class="page" data-view={view}>
        {#if view === 'home'}
          <div class="page-heading">
            <h1>{t('overviewTitle')}</h1><p>{t('overviewDescription')}</p>
          </div>
          <div class="overview">
            <div class="overview-groups">
              <section class="section">
                <div class="section-heading"><h2>{t('sources')}</h2>{@render refreshButton()}</div>
                <div class="glass-group" data-glass="group" aria-busy={checking}>
                  {#if discoveryError}
                    <div class="list-row empty" role="status">
                      <span class="row-glyph"><Bluetooth size={17} /></span>
                      <p>{diagnostic(discoveryError)}</p>
                    </div>
                  {:else if devices?.length}
                    <ul class="device-list">
                      {#each devices as device, index (device.id)}
                        {@const pending = device.state === 'connecting' || device.state === 'reconnecting'}
                        {@const active = device.state === 'connected' || pending}
                        <li class="device-item">
                          <div class="list-row">
                            <span class="row-glyph violet" class:device-pending={pending}><Smartphone size={17} aria-hidden="true" /></span>
                            <div class="row-copy">
                              <strong>{device.name}</strong>
                              <p aria-live="polite">{t(!device.available && !active ? 'deviceUnavailable' : deviceStates[device.state])}</p>
                            </div>
                            {#if device.available || active}
                              <button class="action" data-glass="control" disabled={working}
                                onclick={() => control({ type: active ? 'disconnect' : 'connect', id: device.id })}>
                                {t(pending ? 'cancelConnection' : active ? 'disconnectDevice' : 'connectDevice')}
                              </button>
                            {/if}
                          </div>
                          {#if device.error}<p class="device-notice">{diagnostic(device.error)}</p>{/if}
                          <details>
                            <summary>{t('deviceOptions')}</summary>
                            <p>{t(device.paired === null ? 'pairingUnknown' : device.paired ? 'pairedDevice' : 'unpairedDevice')}</p>
                            <div class="device-policy">
                              <span id={`trust-${index}`}>{t('trustDevice')}</span>
                              <Switch checked={device.policy.trusted} disabled={working} {motion}
                                labelledby={`trust-${index}`} describedby=""
                                flip={() => control({ type: 'setPolicy', id: device.id,
                                  policy: { trusted: !device.policy.trusted, autoConnect: false } })} />
                            </div>
                            <div class="device-policy">
                              <span id={`auto-${index}`}>{t('autoDevice')}</span>
                              <Switch checked={device.policy.autoConnect} disabled={working || !device.policy.trusted} {motion}
                                labelledby={`auto-${index}`} describedby=""
                                flip={() => control({ type: 'setPolicy', id: device.id,
                                  policy: { ...device.policy, autoConnect: !device.policy.autoConnect } })} />
                            </div>
                          </details>
                        </li>
                      {/each}
                    </ul>
                  {:else}
                    <div class="list-row empty" role="status">
                      <span class="row-glyph violet"><Bluetooth size={17} aria-hidden="true" /></span>
                      <div class="row-copy"><strong>{sourceLabel}</strong>{#if !checking}<p>{t('pairFirst')}</p>{/if}</div>
                    </div>
                  {/if}
                </div>
              </section>
              <section class="section">
                <div class="section-heading"><h2>{t('connections')}</h2><span class="count" aria-live="polite">{connectedLabel}</span></div>
                <div class="glass-group" data-glass="group">
                  {@render outputRow()}
                  <div class="list-row" aria-live="polite">
                    <span class="row-glyph blue"><Bluetooth size={16} aria-hidden="true" /></span>
                    <div class="row-copy"><strong>{t('receiver')}</strong><p>{t(receiverLabel)}</p></div>
                    <i class="status-dot" class:positive={receiverLabel === 'receiverReady'} aria-hidden="true"></i>
                  </div>
                </div>
              </section>
            </div>
            {@render bridge()}
          </div>
        {:else if view === 'settings'}
          <div class="page-heading"><h1>{t('settingsTitle')}</h1><p>{t('settingsDescriptionRuntime')}</p></div>
          {#if preferenceMessage}<p class="notice" role="status">{t(preferenceMessage)}</p>{/if}
          <section class="section preferences">
            <div class="section-heading"><h2>{t('audioOutput')}</h2></div>
            {@render outputPreferences()}
          </section>
          <section class="section preferences">
            <div class="section-heading"><h2>{t('microphoneTitle')}</h2>
              <button type="button" class="action" disabled={!desktop || microphoneBusy} onclick={refreshInputs}>{t('refresh')}</button>
            </div>
            <div class="glass-group" data-glass="group">
              <div class="setting-row">
                <div class="row-copy"><strong id="microphone-input-label">{t('microphoneTitle')}</strong><p>{t('microphoneLocalOnly')}</p></div>
                <Choice id="microphone-input" label={t('microphoneTitle')} value={preferences.preferredInputId ?? ''}
                  options={inputChoices} disabled={!desktop || microphoneBusy || saving || !readyToEdit}
                  change={id => changePreferences({ preferredInputId: id || null })} />
              </div>
              <div class="setting-row">
                <div class="row-copy"><strong>{t('microphoneLevel')}</strong>
                  <progress aria-label={t('microphoneLevel')} max="1" value={microphonePeak}></progress>
                  <p>{microphoneBusy ? t('microphoneTesting') : t('microphoneIdle')}</p>
                </div>
                <button class="action" type="button" disabled={!desktop || !inputs} onclick={() => microphoneBusy ? stopMicrophoneTest() : runMicrophoneTest()}>{t(microphoneBusy ? 'microphoneStop' : 'microphoneStart')}</button>
                {#if microphoneBusy}<button class="action" type="button" aria-pressed={microphoneMuted} onclick={muteLocalTest}>{t(microphoneMuted ? 'microphoneUnmute' : 'microphoneMute')}</button>{/if}
              </div>
              {#if microphoneError}<p class="inline-notice" role="status">{t('microphoneFailed')} {diagnostic(microphoneError)}</p>{/if}
            </div>
          </section>
          <section class="section preferences">
            <div class="section-heading"><h2>{t('handsFreeCalling')}</h2></div>
            <div class="glass-group" data-glass="group">
              <div class="setting-row">
                <div class="row-copy"><strong>{t('callingUnavailable')}</strong><p>{t('callingUnavailableDescription')}</p></div>
              </div>
            </div>
          </section>
          <section class="section preferences">
            <div class="section-heading"><h2>{t('windowsIntegration')}</h2></div>
            <div class="glass-group" data-glass="group">
              <div class="setting-row">
                <div class="row-copy"><strong id="startup-label">{t('startAtSignIn')}</strong><p id="startup-description">{t('startAtSignInDescription')}</p></div>
                <Switch checked={startup} disabled={!desktop || startupBusy} {motion}
                  labelledby="startup-label" describedby="startup-description" flip={changeStartup} />
              </div>
              <div class="setting-row">
                <div class="row-copy"><strong id="start-in-tray-label">{t('startInTray')}</strong><p id="start-in-tray-description">{t('startInTrayDescription')}</p></div>
                <Switch checked={preferences.startInTray} disabled={!desktop || saving || !readyToEdit} {motion}
                  labelledby="start-in-tray-label" describedby="start-in-tray-description"
                  flip={() => changePreferences({ startInTray: !preferences.startInTray })} />
              </div>
              <div class="setting-row">
                <div class="row-copy"><strong id="close-to-tray-label">{t('closeToTray')}</strong><p id="close-to-tray-description">{t('closeToTrayDescription')}</p></div>
                <Switch checked={preferences.closeToTray} disabled={!desktop || saving || !readyToEdit} {motion}
                  labelledby="close-to-tray-label" describedby="close-to-tray-description"
                  flip={() => changePreferences({ closeToTray: !preferences.closeToTray })} />
              </div>
              <div class="setting-row"><div class="row-copy"><p>{t('trayQuitDescription')}</p></div></div>
            </div>
          </section>
          <section class="section preferences">
            <div class="section-heading"><h2>{t('softwareUpdate')}</h2></div>
            <div class="glass-group" data-glass="group">
              {#each ['autoCheckUpdates', 'autoDownloadUpdates', 'autoInstallUpdates'] as const as key}
                <div class="setting-row">
                  <div class="row-copy"><strong id={key + '-label'}>{t(key)}</strong></div>
                  <Switch checked={preferences[key]} disabled={!desktop || saving || (!!release.portable && key !== 'autoCheckUpdates')} {motion}
                    labelledby={key + '-label'} describedby="" flip={() => changePreferences({ [key]: !preferences[key] })} />
                </div>
              {/each}
              <div class="setting-row">
                <strong id="update-channel-label">{t('updateChannel')}</strong>
                <Choice id="update-channel" label={t('updateChannel')} value={preferences.updateChannel} disabled={!desktop || saving}
                  options={[{value:'stable',label:t('stable')},{value:'beta',label:t('beta')}]}
                  change={value => changePreferences({ updateChannel: value === 'beta' ? 'beta' : 'stable' })} />
              </div>
              <div class="setting-row">
                <span>{t(release.stage)}</span>
                <button class="action" type="button" disabled={!release.configured} onclick={() => {navigate('about'); void requestUpdate('check');}}>{t('checkForUpdates')}</button>
              </div>
              <div class="setting-row"><button class="action" type="button" onclick={reopenIntro}>{t('reopenIntro')}</button></div>
            </div>
          </section>
          <section class="section preferences">
            <div class="section-heading"><h2>{t('appearanceSection')}</h2></div>
            <div class="glass-group" data-glass="group">
              <div class="setting-row">
                <div class="row-copy"><strong id="language-label">{t('language')}</strong><p>{t('languageDescription')}</p></div>
                <Choice id="language" value={preferences.language} label={t('language')}
                  options={languages.map(option => ({ value: option.value, label: t(option.label) }))}
                  disabled={saving || !readyToEdit} change={value => changePreferences({ language: value as Preferences['language'] })} />
              </div>
              <div class="setting-row">
                <div class="row-copy"><strong id="theme-label">{t('appearance')}</strong><p id="theme-description">{t('themeDescription')}</p></div>
                <div class="segmented" data-glass="control" role="group" aria-labelledby="theme-label" aria-describedby="theme-description">
                  {#each themes as theme (theme)}
                    <button aria-pressed={preferences.theme === theme} disabled={saving || !readyToEdit} onclick={() => changePreferences({ theme })}>{t(theme)}</button>
                  {/each}
                </div>
              </div>
            </div>
          </section>
          <section class="section preferences">
            <div class="section-heading"><h2>{t('effectsSection')}</h2></div>
            <div class="glass-group" data-glass="group">
              <div class="setting-row">
                <div class="row-copy"><strong id="quality-label">{t('visualQuality')}</strong><p>{t('visualQualityDescription')}</p></div>
                <Choice id="quality" value={preferences.visualQuality} label={t('visualQuality')}
                  options={qualities.map(value => ({ value, label: t(value) }))} disabled={saving || !readyToEdit}
                  change={value => changePreferences({ visualQuality: value as VisualQuality })} />
              </div>
              {#each switches as [key, description] (key)}
                <div class="setting-row">
                  <div class="row-copy"><strong id={`${key}-label`}>{t(key)}</strong><p id={`${key}-description`}>{t(description)}</p></div>
                  <Switch checked={preferences[key]} disabled={saving || !readyToEdit}
                    {motion} labelledby={`${key}-label`} describedby={`${key}-description`}
                    flip={() => changePreferences({ [key]: !preferences[key] })} />
                </div>
              {/each}
            </div>
          </section>
        {:else if view === 'diagnostics'}
          <div class="page-heading"><h1>{t('diagnosticsTitle')}</h1><p>{t('diagnosticsDescription')}</p></div>
          <section class="section">
            <div class="section-heading"><h2>{t('receiver')}</h2>{@render refreshButton()}</div>
            <dl class="glass-group" data-glass="group" aria-busy={checking}>
              <div class="definition"><dt>{t('receiver')}</dt><dd>{discoveryError ? diagnostic(discoveryError) : t(receiverLabel)}</dd></div>
              {#if snapshot}<div class="definition"><dt>{t('compatibleSources')}</dt><dd>{devices.filter(device => device.available).length.toLocaleString(language)}</dd></div>{/if}
              <div class="definition"><dt>{t('defaultOutput')}</dt><dd>{outputError ? diagnostic(outputError) : outputLabel}</dd></div>
              <div class="definition"><dt>{t('glassRenderer')}</dt><dd>{t(rendererKind === 'shader' ? 'glassShader' : 'glassFallback')}</dd></div>
            </dl>
          </section>
          <section class="section">
            <div class="section-heading">
              <h2>{t('recentEvents')}</h2>
              <button class="action" data-glass="control" disabled={!snapshot} onclick={saveReport}>{t('exportDiagnostics')}</button>
            </div>
            <div class="glass-group instructions" data-glass="group">
              {#if exported}<p role="status">{t('exportSaved', { path: exported })}</p>{/if}
              {#if snapshot?.diagnostics.length}
                <ul class="diagnostic-list">
                  {#each snapshot.diagnostics.slice(-8).reverse() as event}
                    <li><time>{new Date(event.time * 1000).toLocaleTimeString(language)}</time>
                      {event.code === null && event.event in deviceStates
                        ? t(deviceStates[event.event as DeviceState]) : diagnostic({ stage: event.event, code: event.code })}</li>
                  {/each}
                </ul>
              {:else}<p>{t('noEvents')}</p>{/if}
            </div>
          </section>
          <section class="section">
            <div class="section-heading"><h2>{t('noConnectionTest')}</h2></div>
            <div class="glass-group instructions" data-glass="group">
              <p>{t('connectionHelp')}</p><code>{t('connectionCommand')}</code>
            </div>
          </section>
        {:else}
          <div class="page-heading"><h1>{t('aboutTitle')}</h1><p>{t('aboutDescription')}</p></div>
          <section class="section">
            <div class="glass-group about" data-glass="group">
              <img src="/multihear.svg" alt="" />
              <div><strong>{t('product')}</strong><p>{t('versionLabel', { version })}</p>
                <p>{t('aboutBuild', { channel: t(preferences.updateChannel), arch: 'x64' })}</p></div>
            </div>
          </section>
          <div class="glass-group" data-glass="group">
              <div class="setting-row">
                <strong id="about-channel-label">{t('updateChannel')}</strong>
                <Choice id="about-channel" label={t('updateChannel')} value={preferences.updateChannel} disabled={!desktop || saving}
                  options={[{value:'stable',label:t('stable')},{value:'beta',label:t('beta')}]}
                  change={value => changePreferences({ updateChannel: value === 'beta' ? 'beta' : 'stable' })} />
              </div>
          </div>
          {#if key === pageGeneration}
            <UpdatePanel {t} {language} update={release} review={updateReview && page === 'about'}
              request={requestUpdate} confirmInstall={visible => { updateReview = visible; }}
              cancel={() => void cancelUpdate().catch(() => {})}
              repository={() => void openUpdateRepository().catch(() => { release = { ...release, stage: 'updateUnable' }; })}
              skip={async skippedUpdate => {
                if (await changePreferences({ skippedUpdate })) {
                  updateReview = false;
                  release = { ...release, stage: 'updateSkipped' };
                }
              }} />
          {/if}
          <section class="section">
            <div class="section-heading"><h2>{t('thirdPartyNotices')}</h2></div>
            <div class="glass-group instructions" data-glass="group">
              <p>{t('licenseSummary')}</p>
              <details><summary>GNU GPL-3.0-only</summary><pre class="notices-copy">{projectLicense}</pre></details>
              <details><summary>{t('webView2Exception')}</summary><pre class="notices-copy">{projectException}</pre></details>
              <details><summary>{t('thirdPartyNotices')}</summary><pre class="notices-copy">{notices}</pre></details>
              <button type="button" class="action" onclick={reopenIntro}>{t('reopenIntro')}</button>
            </div>
          </section>
          <section class="section">
            <div class="section-heading"><h2>{t('privacy')}</h2></div>
            <div class="glass-group instructions" data-glass="group"><p>{t('privacyDescription')}</p></div>
          </section>
        {/if}
      </div>
    {/each}
    </div>
    {/if}
  </main>
</div>
