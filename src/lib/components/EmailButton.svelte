<script lang="ts">
  // Opens a NEW EMAIL DRAFT addressed to these people, with a subject, in the
  // email app chosen in Settings → Email (new Outlook by default on Windows).
  // Nothing is sent: the user writes and sends the email themselves.
  // People without an email address are left out (the tooltip names them).
  // When the app can't be opened, the reason shows in a bubble by the button,
  // until the next click anywhere.
  import { emailsOf, mailtoSeparator, mailtoUrl } from '../people';
  import { currentPlatform, openEmailDraft } from '../emailApp';
  import type { Person } from '../types';

  export let recipients: Person[];
  export let subject = '';
  /** Button text; empty for an icon-only button. */
  export let label = 'Email';
  /** For the tooltip: "this project", "this log"… */
  export let what = 'this project';

  $: emails = emailsOf(recipients);
  $: noEmail = recipients.filter(p => !p.email.trim()).map(p => p.name);
  $: title = emails.length === 0
    ? `No email address for the people on ${what}`
    : `New email draft to ${emails.length === 1 ? '1 person' : `${emails.length} people`} on ${what}, in your email app (Settings → Email) — nothing is sent`
      + (noEmail.length ? `\nNo email address: ${noEmail.join(', ')}` : '');

  let button: HTMLButtonElement;
  let busy = false;          // while the email app opens: no second draft
  let error = '';
  let bubble: HTMLDivElement | undefined;
  let bubbleStyle = '';
  const BUBBLE_WIDTH = 300;

  async function open() {
    if (emails.length === 0 || busy) return;
    busy = true;
    dismiss();
    try {
      await openEmailDraft(mailtoUrl(emails, subject, mailtoSeparator(currentPlatform())));
    } catch (e) {
      showError(String(e));
    } finally {
      busy = false;
    }
  }

  function showError(message: string) {
    const r = button.getBoundingClientRect();
    const left = Math.max(8, Math.min(r.left, window.innerWidth - BUBBLE_WIDTH - 8));
    // Under the button — above it near the bottom of the window.
    bubbleStyle = r.bottom + 140 > window.innerHeight
      ? `left: ${left}px; bottom: ${window.innerHeight - r.top + 6}px;`
      : `left: ${left}px; top: ${r.bottom + 6}px;`;
    error = message;
  }

  function dismiss() {
    error = '';
  }

  /** A press anywhere on the page but the bubble closes it. Presses reported
   *  outside the page (negative coordinates: the window frame) don't count. */
  function onWindowMousedown(e: MouseEvent) {
    const onPage = e.clientX >= 0 && e.clientY >= 0
      && e.clientX <= window.innerWidth && e.clientY <= window.innerHeight;
    if (error && onPage && !bubble?.contains(e.target as Node)) dismiss();
  }

  /** Moves the bubble up to the app's outer element, which holds the theme
   *  colors: no card or panel around the button can clip or shift it there. */
  function portal(node: HTMLElement) {
    (node.parentElement?.closest('.app-shell') ?? document.body).appendChild(node);
    return { destroy: () => node.remove() };
  }
</script>

<svelte:window on:mousedown={onWindowMousedown} />

<!-- Clicks and Enter stay on the button: it often sits inside a row that
     opens an editor. -->
<button
  type="button" class="email-btn" class:icon-only={!label} bind:this={button}
  disabled={emails.length === 0 || busy} {title} aria-label={label || `Email the people on ${what}`}
  on:click|stopPropagation={open}
  on:keydown|stopPropagation
>
  <svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linejoin="round" aria-hidden="true">
    <rect x="1.75" y="3.25" width="12.5" height="9.5" rx="1.5" />
    <path d="M2.25 4.25 8 8.5l5.75-4.25" stroke-linecap="round" />
  </svg>
  {#if label}<span>{label}</span>{/if}
</button>

{#if error}
  <div class="email-error" role="alert" style="{bubbleStyle} width: {BUBBLE_WIDTH}px;" bind:this={bubble} use:portal>
    <span>{error}</span>
    <button type="button" class="email-error-close" aria-label="Close" title="Close" on:click={dismiss}>×</button>
  </div>
{/if}

<style>
  .email-btn {
    display: inline-flex; align-items: center; gap: 4px;
    flex-shrink: 0;
    font-size: 11px; font-weight: 500; color: var(--text-muted);
    background: none; border: 1px solid var(--border);
    border-radius: 999px; padding: 2px 8px;
    cursor: pointer; font-family: inherit; line-height: 1.4;
    transition: color 0.15s, border-color 0.15s, background 0.15s;
  }
  .email-btn svg { width: 13px; height: 13px; flex-shrink: 0; }
  .email-btn:hover:not(:disabled) { color: var(--accent); border-color: var(--accent); }
  .email-btn:disabled { opacity: 0.45; cursor: not-allowed; }
  .email-btn.icon-only { border-color: transparent; padding: 1px 3px; border-radius: 4px; }
  .email-btn.icon-only:hover:not(:disabled) { background: var(--surface-3); border-color: transparent; }

  .email-error {
    position: fixed; z-index: 1000;
    max-width: calc(100vw - 16px); box-sizing: border-box;
    display: flex; align-items: flex-start; gap: 8px;
    padding: 8px 8px 8px 12px;
    background: var(--surface); color: #ef4444;
    border: 1px solid rgba(239,68,68,0.45); border-radius: 8px;
    box-shadow: 0 4px 16px rgba(0,0,0,0.15);
    font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', sans-serif;
    font-size: 12px; line-height: 1.45; text-align: left; white-space: normal;
  }
  .email-error span { flex: 1; min-width: 0; overflow-wrap: anywhere; }
  .email-error-close {
    flex-shrink: 0; background: none; border: none; padding: 0 2px;
    color: var(--text-muted); font-size: 15px; line-height: 1; cursor: pointer; font-family: inherit;
  }
  .email-error-close:hover { color: var(--text); }
</style>
