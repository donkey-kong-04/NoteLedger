import { describe, expect, it } from 'vitest';
import { emailAppOptions, resolveEmailApp } from './emailApp';

const ids = (platform: string) => emailAppOptions(platform).map(o => o.id);

describe('emailAppOptions', () => {
  it('offers new Outlook first on Windows, then classic Outlook and the Windows default', () => {
    expect(ids('Win32')).toEqual(['outlook-new', 'outlook-classic', 'default']);
  });

  it('offers the default app first on macOS, then Outlook for Mac', () => {
    expect(ids('MacIntel')).toEqual(['default', 'outlook-mac']);
  });

  it('offers only the default app elsewhere', () => {
    expect(ids('Linux x86_64')).toEqual(['default']);
    expect(ids('')).toEqual(['default']);
  });
});

describe('resolveEmailApp', () => {
  it("is the platform's default when nothing is stored", () => {
    expect(resolveEmailApp(null, 'Win32')).toBe('outlook-new');
    expect(resolveEmailApp(null, 'MacIntel')).toBe('default');
  });

  it('keeps a stored choice offered on the platform', () => {
    expect(resolveEmailApp('outlook-classic', 'Win32')).toBe('outlook-classic');
    expect(resolveEmailApp('default', 'Win32')).toBe('default');
    expect(resolveEmailApp('outlook-mac', 'MacIntel')).toBe('outlook-mac');
  });

  it("falls back to the platform's default for another platform's app or junk", () => {
    expect(resolveEmailApp('outlook-mac', 'Win32')).toBe('outlook-new');
    expect(resolveEmailApp('outlook-new', 'MacIntel')).toBe('default');
    expect(resolveEmailApp('thunderbird', 'Win32')).toBe('outlook-new');
    expect(resolveEmailApp('', 'MacIntel')).toBe('default');
  });
});
