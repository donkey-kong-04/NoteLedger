<script lang="ts">
  // Weeks / Months / Quarters: the zoom of every event timeline (the project
  // cards' and the Timeline page's), one setting remembered per machine.
  import { timelineZoom } from '../store';
  import { ZOOMS } from '../timeline';

  export let small = false;
</script>

<div class="zoom" class:small role="group" aria-label="Timeline zoom">
  {#each ZOOMS as z (z.id)}
    <button
      class:active={$timelineZoom === z.id} aria-pressed={$timelineZoom === z.id}
      title="Timelines by {z.label.toLowerCase()}"
      on:click={() => timelineZoom.set(z.id)}
    >{z.label}</button>
  {/each}
</div>

<style>
  .zoom {
    display: inline-flex; align-items: center; gap: 2px;
    padding: 2px;
    background: var(--surface-3);
    border: 1px solid var(--border);
    border-radius: 8px;
    flex-shrink: 0;
  }
  button {
    padding: 4px 10px;
    background: none; border: none; border-radius: 6px;
    color: var(--text-muted);
    font-family: inherit; font-size: 12px; font-weight: 600;
    cursor: pointer;
    transition: background 0.15s, color 0.15s;
  }
  button:hover { color: var(--text); background: var(--surface-hover); }
  button.active, button.active:hover { background: var(--accent); color: #fff; }
  .small { border-radius: 7px; }
  .small button { padding: 2px 8px; font-size: 11px; border-radius: 5px; }
</style>
