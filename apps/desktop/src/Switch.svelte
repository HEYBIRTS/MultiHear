<!-- MultiHear-authored portions: GPL-3.0-only with the permission in LICENSE-EXCEPTION.md. -->
<script lang="ts">
  import { Spring } from 'svelte/motion';
  import { spring } from './motion';

  let { checked, disabled, motion, labelledby, describedby, flip }: {
    checked: boolean;
    disabled: boolean;
    motion: boolean;
    labelledby: string;
    describedby: string;
    flip: () => void;
  } = $props();
  const position = new Spring(0, spring);

  $effect(() => {
    void position.set(Number(checked), { instant: !motion });
  });

  let stretch = $derived(1 + Math.min(.20, Math.abs(position.target - position.current) * .22));
</script>

<button type="button" class="switch" data-glass="control" role="switch" aria-checked={checked}
  aria-labelledby={labelledby} aria-describedby={describedby} {disabled} onclick={flip}>
  <span style:transform={`translateX(${position.current * 19}px) scaleX(${stretch})`}></span>
</button>
