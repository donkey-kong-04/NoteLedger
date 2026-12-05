<script lang="ts">
  // Opens a NEW EMAIL DRAFT in the default mail app (new Outlook when it is
  // the default for email links) addressed to these people, with a subject.
  // Nothing is sent: the user writes and sends the email themselves.
  // People without an email address are left out (the tooltip names them).
  import { openLink } from '../types';
  import { emailsOf, mailtoSeparator, mailtoUrl } from '../people';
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
    : `New email draft to ${emails.length === 1 ? '1 person' : `${emails.length} people`} on ${what}, in your mail app — nothing is sent`
      + (noEmail.length ? `\nNo email address: ${noEmail.join(', ')}` : '');

  function open() {
    if (emails.length === 0) return;
    const platform = typeof navigator !== 'undefined' ? navigator.platform : '';
    openLink(mailtoUrl(emails, subject, mailtoSeparator(platform)))
      .catch(e => console.error('openLink (mailto) failed:', e));
  }
</script>

<!-- Clicks and Enter stay on the button: it often sits inside a row that
     opens an editor. -->
<button
  type="button" class="email-btn" class:icon-only={!label}
  disabled={emails.length === 0} {title} aria-label={label || `Email the people on ${what}`}
  on:click|stopPropagation={open}
  on:keydown|stopPropagation
>
  <svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linejoin="round" aria-hidden="true">
    <rect x="1.75" y="3.25" width="12.5" height="9.5" rx="1.5" />
    <path d="M2.25 4.25 8 8.5l5.75-4.25" stroke-linecap="round" />
  </svg>
  {#if label}<span>{label}</span>{/if}
</button>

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
</style>
