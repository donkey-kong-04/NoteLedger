import { invoke } from '@tauri-apps/api/core';

// ── Email app (Settings → Email) ──────────────────────────────────────────────
// Which app opens the Email buttons' drafts. Saved on this computer only
// (localStorage, like the calendar's weekend toggle), not in the database: the
// apps differ between Windows and macOS.
//
// Handing a `mailto:` link to the system opens whatever it uses for email
// links (on Windows: Default apps → MAILTO), which can be a browser. The
// Outlook choices open Outlook itself — see src-tauri/src/email_draft.rs, which
// matches these ids.

export type EmailAppId = 'outlook-new' | 'outlook-classic' | 'outlook-mac' | 'default';

export interface EmailAppOption {
  id: EmailAppId;
  label: string;
  /** What the choice does, for Settings. */
  description: string;
}

const STORAGE_KEY = 'noteledger.emailApp';

const WINDOWS_APPS: EmailAppOption[] = [
  { id: 'outlook-new', label: 'Outlook (new)',
    description: 'Opens the draft in the new Outlook for Windows, whatever Windows uses for email links.' },
  { id: 'outlook-classic', label: 'Outlook (classic)',
    description: 'Opens the draft in classic Outlook (Microsoft 365 / Office), whatever Windows uses for email links.' },
  { id: 'default', label: 'Windows default email app',
    description: 'Hands the draft to the app Windows uses for email links (Settings → Apps → Default apps → MAILTO). If that is a browser, the browser opens.' },
];

const MAC_APPS: EmailAppOption[] = [
  { id: 'default', label: 'Default email app',
    description: 'Opens the draft in the app macOS uses for email links (Mail → Settings → General → Default email reader).' },
  { id: 'outlook-mac', label: 'Microsoft Outlook',
    description: 'Opens the draft in Microsoft Outlook, whatever the default email app is.' },
];

const OTHER_APPS: EmailAppOption[] = [
  { id: 'default', label: 'Default email app',
    description: 'Opens the draft in the app the system uses for email links.' },
];

/** The web view's `navigator.platform`: 'Win32' on Windows, 'MacIntel' on macOS. */
export function currentPlatform(): string {
  return typeof navigator !== 'undefined' ? navigator.platform : '';
}

/** The email apps offered on `platform`; the first one is its default. */
export function emailAppOptions(platform: string): EmailAppOption[] {
  if (/^win/i.test(platform)) return WINDOWS_APPS;
  if (/^mac/i.test(platform)) return MAC_APPS;
  return OTHER_APPS;
}

/** `stored` when it is one of `platform`'s email apps, else that platform's default. */
export function resolveEmailApp(stored: string | null, platform: string): EmailAppId {
  const options = emailAppOptions(platform);
  return options.find(o => o.id === stored)?.id ?? options[0].id;
}

/** The email app chosen on this computer (the platform's default if none is). */
export function loadEmailApp(platform = currentPlatform()): EmailAppId {
  let stored: string | null = null;
  try { stored = localStorage.getItem(STORAGE_KEY); } catch { /* no storage: default */ }
  return resolveEmailApp(stored, platform);
}

export function saveEmailApp(id: EmailAppId) {
  try { localStorage.setItem(STORAGE_KEY, id); } catch { /* convenience only */ }
}

/**
 * Open a new draft for the `mailto:` link `url` in `app` (by default the one
 * chosen in Settings). Nothing is sent. Rejects with a message for the user
 * when the app can't be opened — e.g. it isn't installed.
 */
export async function openEmailDraft(url: string, app: EmailAppId = loadEmailApp()): Promise<void> {
  await invoke('open_email_draft', { app, url });
}
