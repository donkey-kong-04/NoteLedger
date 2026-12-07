<script lang="ts">
  import { settings, loadAll, filterDrawerOpen, logsHidden } from '$lib/store';
  import { onMount, tick } from 'svelte';
  import { goto } from '$app/navigation';
  import { listen } from '@tauri-apps/api/event';
  import { invoke } from '@tauri-apps/api/core';
  import NavTabs from '$lib/components/NavTabs.svelte';
  // Baked in at build time by Vite; package.json is the version source of
  // truth, kept in sync with tauri.conf.json/Cargo.toml by the release bump.
  import { version } from '../../package.json';

  onMount(() => {
    loadAll();
    // Tray icon left-click: hide the logs and switch to the Project view (where
    // the links are) first, and only then ask Rust to bring the window
    // forward, so the logs are never on screen on the way.
    const unlisten = listen('show-logs-hidden', async () => {
      logsHidden.set(true);
      await goto('/projects');
      await tick();
      await invoke('show_main_window');
    });
    return () => { unlisten.then(f => f()); };
  });

  $: isDark = $settings.dark_mode;
</script>

<div class="app-shell" class:dark={isDark} class:drawer-open={$filterDrawerOpen}>
  <div class="nav-bar">
    <span class="app-logo">Note Ledger <span class="app-version">{version}</span></span>
    <NavTabs />
  </div>
  <div class="page-slot">
    <slot />
  </div>
</div>

<style>
  .app-shell {
    --accent:       #6366f1;
    --accent-muted: #a5b4fc;
    --link:         #2563eb;
    --text:         #111827;
    --text-muted:   #6b7280;
    --surface:      #ffffff;
    --surface-2:    #f3f4f6;
    --surface-3:    #e5e7eb;
    --surface-hover:#dde0e8;
    --card-bg:      #ffffff;
    --border:       #e5e7eb;
    --project-header: #ccd2dd;
    --bg:           #f3f4f6;
    /* "Me": the person set as the user on the People page — their chips,
       their logs and their projects stand out in this color everywhere. */
    --me:           #c026d3;
    --me-text:      #a21caf;
    --me-soft:      rgba(192,38,211,0.10);
    height: 100vh;
    display: flex;
    flex-direction: column;
    background: var(--surface-2);
    transition: padding-left 0.2s ease;
  }

  /* The filter drawer (fixed, left) pushes the content aside instead of
     covering it; width must match .drawer in FilterPanel.svelte. */
  .app-shell.drawer-open {
    padding-left: min(440px, 92vw);
  }

  /* Logo left, tabs centered — as grid tracks (not absolute positioning) so
     they can't overlap when the open filter drawer narrows the shell. */
  .nav-bar {
    display: grid;
    grid-template-columns: 1fr auto 1fr;
    align-items: center;
    padding: 6px 20px;
    background: var(--surface);
    border-bottom: 1px solid var(--border);
    flex-shrink: 0;
  }
  .app-logo {
    justify-self: start;
    font-size: 16px; font-weight: 700; color: var(--text);
    letter-spacing: -0.01em; user-select: none;
    white-space: nowrap;
  }
  .app-version {
    font-size: 11px; font-weight: 500; color: var(--text-muted);
    letter-spacing: 0;
  }

  .page-slot {
    flex: 1; min-height: 0;
    display: flex; flex-direction: column;
  }
  .page-slot > :global(*) { flex: 1; min-height: 0; }

  /* Log search hits (titles, open/closed points) — same yellow in both themes. */
  :global(mark.search-hit) {
    background: #fde047;
    color: #111827;
    border-radius: 2px;
  }

  .app-shell.dark {
    --link:         #60a5fa;
    --text:         #f3f4f6;
    --text-muted:   #9ca3af;
    --surface:      #111827;
    --surface-2:    #1f2937;
    --surface-3:    #374151;
    --surface-hover:#4b5563;
    --card-bg:      #1f2937;
    --border:       #374151;
    --project-header: #374151;
    --bg:           #111827;
    --me-text:      #f0abfc;
    --me-soft:      rgba(217,70,239,0.16);
  }
</style>
