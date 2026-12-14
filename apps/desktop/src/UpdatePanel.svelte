<!-- MultiHear-authored portions: GPL-3.0-only with the permission in LICENSE-EXCEPTION.md. -->
<script lang="ts">
  import { Download, ExternalLink, RefreshCw } from '@lucide/svelte';
  import { version } from '../package.json';
  import type { Message } from './i18n';
  import { openPortableRelease } from './native';
  import type { UpdateView } from './native';

  let { t, language, update, review, request, confirmInstall, cancel, repository, skip }: {
    t: (key: Message, values?: Record<string, string | number>) => string;
    language: string;
    update: UpdateView;
    review: boolean;
    request: (action: 'check' | 'download' | 'install') => void;
    confirmInstall: (show: boolean) => void;
    cancel: () => void;
    repository: () => void;
    skip: (version: string) => void;
  } = $props();
  let linkFailed = $state(false);
  let modal: HTMLDialogElement;
  let busy = $derived(['updateChecking', 'updateDownloading', 'updateVerifying', 'updateInstalling'].includes(update.stage));
  let ready = $derived(update.stage === 'updateReady' || update.stage === 'updateAudioBusy');
  let releaseDate = $derived(update.release?.date ? new Date(update.release.date) : null);
  const formatSize = (bytes: number) => new Intl.NumberFormat(language, { maximumFractionDigits: 1 }).format(bytes / 1048576);

  $effect(() => {
    if (!modal) return;
    if (review && !modal.open) modal.showModal();
    else if (!review && modal.open) modal.close();
  });
</script>

<section class="section">
  <div class="section-heading"><h2>{t('softwareUpdate')}</h2></div>
  <div class="glass-group" data-glass="group">
    <div class="setting-row">
      <div class="row-copy" aria-live="polite">
        <strong>{t(update.stage)}</strong>
        {#if update.portable}<p>{t('updatePortable')}</p>{/if}
        {#if update.release}<p>{t('latestVersion', { version: update.release.version })}</p>{/if}
        {#if update.lastCheck}<p>{t('lastUpdateCheck', { date: new Date(update.lastCheck * 1000).toLocaleString(language) })}</p>{/if}
      </div>
      <button class="action" type="button" data-glass="control" disabled={busy || !update.configured} onclick={() => request('check')}>
        <RefreshCw size={15} aria-hidden="true" />{t('checkForUpdates')}
      </button>
    </div>
    {#if update.release}
      <div class="setting-row">
        <div class="row-copy"><strong>{t('releaseNotes')}</strong></div>
        <button class="action" type="button" data-glass="control" onclick={() => confirmInstall(true)}>{t('reviewUpdate')}</button>
      </div>
    {/if}
    {#if update.repository}
      <div class="setting-row">
        <div class="row-copy"><strong>{t('sourceRepository')}</strong></div>
        <button class="action" type="button" data-glass="control" onclick={repository}><ExternalLink size={15} aria-hidden="true" />{t('openRepository')}</button>
      </div>
    {/if}
  </div>
</section>

<dialog class="update-dialog" bind:this={modal} onclose={() => confirmInstall(false)} aria-labelledby="update-dialog-title">
  <header class="update-intro">
    <img src="/multihear.svg" alt="" />
    <div><h2 id="update-dialog-title">{update.release?.title || t('softwareUpdate')}</h2>
      {#if update.release}<p>{t('versionChange', { installed: version, next: update.release.version })}</p>{/if}
    </div>
  </header>
  {#if update.release}
    <div class="update-meta">
      {#if releaseDate && !Number.isNaN(releaseDate.getTime())}<time>{releaseDate.toLocaleDateString(language, { dateStyle: 'long' })}</time>{/if}
      {#if update.release.size}<span>{t('updateSize', { size: formatSize(update.release.size) })}</span>{/if}
    </div>
    <div class="update-notes"><strong>{t('whatsNew')}</strong><p>{update.release.notes || t('noReleaseNotes')}</p></div>
  {/if}
  <p class="update-status" role="status">{t(update.stage)}</p>
  {#if update.stage === 'updateDownloading'}
    <progress aria-label={t('updateDownloading')} value={update.total ? update.received : undefined} max={update.total ?? 1}></progress>
    <p>{t('updateSize', { size: formatSize(update.received) })}</p>
  {/if}
  {#if ready}<p class="update-install-note">{t('updateRestartNote')}</p>{/if}
  <footer class="update-actions">
    <button class="action" type="button" onclick={() => confirmInstall(false)}>{t('remindLater')}</button>
    {#if update.stage === 'updateDownloading'}
      <button class="action" type="button" onclick={cancel}>{t('cancelDownload')}</button>
    {:else if update.portable && update.release && update.stage === 'updateAvailable'}
      {#if linkFailed}<p role="alert">{t('updateUnable')}</p>{/if}
      <button class="action primary" type="button" onclick={() => void openPortableRelease().catch(() => { linkFailed = true; })}>{t('portableDownload')}</button>
    {:else if !update.portable && update.release && !busy && update.stage !== 'updateSkipped'}
      {#if !ready}<button class="action" type="button" onclick={() => skip(update.release?.version ?? '')}>{t('skipUpdate')}</button>{/if}
      <button class="action primary" type="button" onclick={() => request(ready ? 'install' : 'download')}>
        <Download size={15} aria-hidden="true" />{t(update.stage === 'updateAudioBusy' ? 'disconnectAndInstall' : ready ? 'installUpdate' : 'downloadUpdate')}
      </button>
    {/if}
  </footer>
</dialog>
