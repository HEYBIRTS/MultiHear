<!-- MultiHear-authored portions: GPL-3.0-only with the permission in LICENSE-EXCEPTION.md. -->
<script lang="ts">
  import { Check, ChevronsUpDown } from '@lucide/svelte';

  let { id, value, options, disabled, label, change }: {
    id: string;
    value: string;
    options: ReadonlyArray<{ value: string; label: string }>;
    disabled: boolean;
    label: string;
    change: (value: string) => void;
  } = $props();
  let trigger: HTMLButtonElement;
  let popup: HTMLDivElement;
  let open = $state(false);

  function position() {
    const box = trigger.getBoundingClientRect();
    const roomBelow = window.innerHeight - box.bottom - 17;
    const roomAbove = box.top - 17;
    const above = roomBelow < 12 + options.length * 37 && roomAbove > roomBelow;
    popup.style.left = `${Math.max(10, box.right - 174)}px`;
    popup.style.maxHeight = `${Math.max(40, above ? roomAbove : roomBelow)}px`;
    popup.style.top = above ? 'auto' : `${box.bottom + 7}px`;
    popup.style.bottom = above ? `${window.innerHeight - box.top + 7}px` : 'auto';
  }

  function select(next: string) {
    popup.hidePopover();
    trigger.focus();
    change(next);
  }

  function move(event: KeyboardEvent) {
    if (!['ArrowDown', 'ArrowUp', 'Home', 'End'].includes(event.key)) return;
    const choices = Array.from(popup.querySelectorAll('button'));
    const current = choices.findIndex(item => item === document.activeElement);
    const next = event.key === 'Home' ? 0 : event.key === 'End' ? choices.length - 1 :
      (current + (event.key === 'ArrowDown' ? 1 : -1) + choices.length) % choices.length;
    event.preventDefault();
    choices[next]?.focus();
  }
</script>

<button type="button" class="choice" data-glass="control" {id} {disabled} bind:this={trigger}
  aria-expanded={open} aria-controls={`${id}-options`} aria-labelledby={`${id}-label ${id}-value`}
  popovertarget={`${id}-options`} onclick={position}>
  <span id={`${id}-value`}>{options.find(option => option.value === value)?.label}</span>
  <ChevronsUpDown size={14} aria-hidden="true" />
</button>
<div class="choice-popup" popover="auto" id={`${id}-options`} bind:this={popup} data-glass="lens" data-open={open}
  role="group" aria-label={label}
  ontoggle={(event) => {
    open = event.newState === 'open';
    if (open) popup.querySelector<HTMLButtonElement>('[aria-pressed="true"]')?.focus();
  }}>
  {#each options as option (option.value)}
    <button type="button" aria-pressed={option.value === value} onclick={() => select(option.value)} onkeydown={move}>
      <span>{option.label}</span>
      {#if option.value === value}<Check size={14} aria-hidden="true" />{/if}
    </button>
  {/each}
</div>
