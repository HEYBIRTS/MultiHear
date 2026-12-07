<!-- MultiHear-authored portions: GPL-3.0-only with the permission in LICENSE-EXCEPTION.md. -->
<script lang="ts">
  import { ArrowLeft, ArrowRight } from '@lucide/svelte';
  import { Spring } from 'svelte/motion';
  import { settle } from './motion';
  import type { Message } from './i18n';
  import type { Device, Preferences } from './native';
  import IntroScene from './IntroScene.svelte';

  let { t, stage, mode, motion, saving, desktop, devices, busy, configured, settings, startup,
    move, complete, pair, connect, trust, changeStartup, save }: {
    t: (key: Message, values?: Record<string, string | number>) => string;
    stage: number;
    mode: 'first' | 'review' | 'new';
    motion: boolean;
    saving: boolean;
    desktop: boolean;
    devices: Device[];
    busy: boolean;
    configured: boolean;
    settings: Preferences;
    startup: boolean;
    move: (step: number) => void;
    complete: (skipped: boolean) => void;
    pair: () => void;
    connect: (device: Device) => void;
    trust: (device: Device) => void;
    changeStartup: () => void;
    save: (form: Partial<Preferences>) => void;
  } = $props();

  const steps = [
    ['introWelcome', 'introWelcomeBody', 'welcome'],
    ['introPair', 'introPairBody', 'pair'],
    ['introTogether', 'introTogetherBody', 'mix'],
    ['introTrust', 'introTrustBody', 'trust'],
    ['introBackground', 'introBackgroundBody', 'tray'],
    ['introUpdate', 'introUpdateBody', 'update'],
    ['introPrivate', 'introPrivateBody', 'privacy'],
    ['introReady', 'introReadyBody', 'ready'],
  ] as const;
  const highlights = [
    ['whatsNewTitle', 'whatsNewBody', 'highlights'],
    steps[4],
    steps[5],
  ] as const;
  let pages = $derived(mode === 'new' ? highlights : steps);
  let index = $derived(Math.max(0, Math.min(stage, pages.length - 1)));
  let last = $derived(index === pages.length - 1);
  let choice = $state('');
  let available = $derived(devices.filter(device => device.available));
  let selected = $derived(available.find(device => device.id === choice) ?? available[0]);
  const position = new Spring(0, settle);
  let settleVisual = $derived(Math.max(-1, Math.min(1, position.current - index)));
  $effect(() => { void position.set(index, { instant: !motion }); });
</script>

<article class="introduction" aria-labelledby="intro-title">
  <div class="intro-top"><span>{t('product')}</span></div>
  {#key mode + index}
    <div class="intro-visual" style:--intro-shift={`${settleVisual * 16}px`} aria-hidden="true">
      <IntroScene scene={pages[index][2]} />
    </div>
    <div class="intro-copy">
      <h1 id="intro-title">{t(pages[index][0])}</h1>
      <p>{t(pages[index][1])}</p>
    </div>
  {/key}

  {#if mode !== 'new'}
    {#if index === 1 || index === 3 || index === 4}
      <div class="intro-options">
        {#if index === 4}
          <label class="intro-toggle"><input type="checkbox" disabled={!desktop || busy} checked={startup} onchange={changeStartup} />{t('startAtSignIn')}</label>
          <label class="intro-toggle"><input type="checkbox" disabled={saving} checked={settings.startInTray} onchange={event => save({ startInTray: event.currentTarget.checked })} />{t('startInTray')}</label>
          <label class="intro-toggle"><input type="checkbox" disabled={saving} checked={settings.closeToTray} onchange={event => save({ closeToTray: event.currentTarget.checked })} />{t('closeToTray')}</label>
        {:else if selected}
          <div class="intro-device">
            <select aria-label={t('sources')} bind:value={choice}>
              <option value="">{available[0].name}</option>
              {#each available.slice(1) as device (device.id)}<option value={device.id}>{device.name}</option>{/each}
            </select>
            {#if index === 1}
              <button type="button" class="action" data-glass="control" disabled={!desktop || busy || selected.state !== 'available' && selected.state !== 'disconnected' && selected.state !== 'error'}
                onclick={() => selected && connect(selected)}>{t(selected.state === 'connected' ? 'deviceConnected' : 'connectDevice')}</button>
            {:else}
              <button type="button" class="action" data-glass="control" disabled={!desktop || busy}
                onclick={() => selected && trust(selected)}>{t(selected.policy.autoConnect ? 'introDisableAuto' : 'introEnableAuto')}</button>
            {/if}
          </div>
        {:else}<p>{t('noSources')}</p>{/if}
        {#if index === 1}<button type="button" class="action" data-glass="control" disabled={!desktop} onclick={pair}>{t('openBluetoothSettings')}</button>{/if}
      </div>
    {:else if index === 5}
      <div class="intro-options">
        {#if !configured}<p>{t('updateUnconfigured')}</p>{/if}
        <label class="intro-toggle"><input type="checkbox" disabled={saving} checked={settings.autoCheckUpdates} onchange={event => save({ autoCheckUpdates: event.currentTarget.checked })} />{t('autoCheckUpdates')}</label>
        <label class="intro-toggle"><input type="checkbox" disabled={saving} checked={settings.autoInstallUpdates} onchange={event => save({ autoInstallUpdates: event.currentTarget.checked })} />{t('autoInstallUpdates')}</label>
      </div>
    {/if}
  {/if}
  <div class="intro-dots" role="group" aria-label={t('introPages')}>
    {#each pages as _, step}
      <button type="button" class:current={step === index} aria-current={step === index ? 'step' : undefined}
        aria-label={t('introPage', { page: step + 1, total: pages.length })}
        disabled={saving} onclick={() => move(step)}></button>
    {/each}
  </div>
  <footer class="intro-actions">
    {#if index > 0}<button type="button" class="action intro-secondary" disabled={saving} onclick={() => move(index - 1)}><ArrowLeft size={15} />{t('introBack')}</button>{/if}
    <button type="button" class="action primary" data-glass="control" disabled={saving}
      onclick={() => last ? complete(false) : move(index + 1)}>
      {t(mode === 'new' ? 'introContinue' : last ? 'introGetStarted' : 'introContinue')}<ArrowRight size={16} aria-hidden="true" />
    </button>
    <button type="button" class="action intro-secondary" disabled={saving} onclick={() => complete(true)}>{t(mode === 'new' ? 'dismissWhatsNew' : 'introSkip')}</button>
  </footer>
</article>
