import DOMPurify from 'dompurify';

// Descriptions are stored as raw editor HTML, so every path that turns that
// HTML back into DOM ({@html ...} renders, editor.innerHTML loads) must go
// through this. The allowlist covers exactly what RichTextEditor produces:
// formatting tags, lists, tables, styled spans, pasted links and pasted
// images. Event handlers, scripts and javascript: URLs are stripped.
const ALLOWED_TAGS = [
  'a', 'b', 'i', 'u', 's', 'em', 'strong',
  'p', 'div', 'span', 'br',
  'ul', 'ol', 'li',
  'table', 'thead', 'tbody', 'tr', 'th', 'td',
  'font', 'img',
];

const ALLOWED_ATTR = ['href', 'style', 'color', 'colspan', 'rowspan', 'src', 'alt'];

// Images are kept only when embedded as data:image/… URLs: that is how the
// editor stores pasted images, and the only image source the CSP allows
// besides the app itself. blob:, file:, cid: and http(s) sources (pasted
// from Outlook, Word or a web page) would not survive a reload, so the
// <img> is dropped instead of being saved broken.
const DATA_IMAGE = /^data:image\/[a-z0-9.+-]+;base64,/i;

// Registered on first use, not at import: outside a browser (the Node unit
// tests import modules that import this one) DOMPurify has no DOM and no
// addHook, and an import-time call would crash the whole test file.
let hookAdded = false;
function addImageHook() {
  if (hookAdded) return;
  DOMPurify.addHook('afterSanitizeAttributes', (node) => {
    if (node.nodeName === 'IMG' && !DATA_IMAGE.test(node.getAttribute('src') ?? '')) {
      node.remove();
    }
  });
  hookAdded = true;
}

export function sanitizeHtml(html: string): string {
  addImageHook();
  return DOMPurify.sanitize(html, { ALLOWED_TAGS, ALLOWED_ATTR });
}
