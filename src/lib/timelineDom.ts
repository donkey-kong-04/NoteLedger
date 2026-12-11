// Browser-only helpers of the event timelines (TimelineTrack, ProjectTimeline,
// the Timeline page): text measuring, drag to scroll, and keeping the same day
// in the middle while a timeline is re-laid out.

import { daysBetween } from './timeline';
import type { TimelineRange } from './timeline';

/** Font of the event cards — keep in step with the CSS of TimelineTrack.svelte. */
export const CARD_FONT_FAMILY = "-apple-system, BlinkMacSystemFont, 'Segoe UI', sans-serif";

let ctx: CanvasRenderingContext2D | null | undefined;
const widths = new Map<string, number>();

/** Width in px of `text` drawn in `font` (CSS font shorthand), on one line. */
export function textWidth(text: string, font: string): number {
  const key = `${font}\u0000${text}`;
  let width = widths.get(key);
  if (width === undefined) {
    if (ctx === undefined) ctx = document.createElement('canvas').getContext('2d');
    if (ctx) {
      ctx.font = font;
      width = ctx.measureText(text).width;
    } else {
      width = text.length * 7;
    }
    if (widths.size > 5000) widths.clear();
    widths.set(key, width);
  }
  return width;
}

/**
 * Drag to scroll: press the timeline (its background or a card) and drag to
 * move it like a map — sideways, and up/down too with `vertical`. A press
 * only becomes a drag past a few pixels, and the click that ends a drag is
 * swallowed, so a plain click still opens an event. Touch scrolls natively.
 * While dragging, the element carries a `data-panning` attribute (cursor).
 */
export function dragScroll(node: HTMLElement, options: { vertical?: boolean } = {}) {
  let vertical = !!options.vertical;
  let pointerId: number | null = null;
  let startX = 0, startY = 0, startLeft = 0, startTop = 0;
  let dragging = false;

  function onDown(e: PointerEvent) {
    if (e.button !== 0 || e.pointerType === 'touch') return;
    // Not on the scrollbars.
    const r = node.getBoundingClientRect();
    if (e.clientX - r.left >= node.clientLeft + node.clientWidth) return;
    if (e.clientY - r.top >= node.clientTop + node.clientHeight) return;
    pointerId = e.pointerId;
    startX = e.clientX;
    startY = e.clientY;
    startLeft = node.scrollLeft;
    startTop = node.scrollTop;
    dragging = false;
  }

  function onMove(e: PointerEvent) {
    if (e.pointerId !== pointerId) return;
    if (!(e.buttons & 1)) { // released outside without us noticing
      end();
      return;
    }
    const dx = e.clientX - startX;
    const dy = e.clientY - startY;
    if (!dragging) {
      if (Math.hypot(dx, dy) < 5) return;
      dragging = true;
      try { node.setPointerCapture(e.pointerId); } catch { /* best effort */ }
      node.dataset.panning = '';
      window.getSelection()?.removeAllRanges();
    }
    node.scrollLeft = startLeft - dx;
    if (vertical) node.scrollTop = startTop - dy;
  }

  function onUp(e: PointerEvent) {
    if (e.pointerId !== pointerId) return;
    const wasDragging = dragging;
    end();
    if (!wasDragging) return;
    // The click that ends the drag must not open the card under the pointer.
    const swallow = (ev: Event) => { ev.stopPropagation(); ev.preventDefault(); };
    window.addEventListener('click', swallow, { capture: true, once: true });
    setTimeout(() => window.removeEventListener('click', swallow, { capture: true }));
  }

  function end() {
    pointerId = null;
    dragging = false;
    delete node.dataset.panning;
  }

  node.addEventListener('pointerdown', onDown);
  node.addEventListener('pointermove', onMove);
  node.addEventListener('pointerup', onUp);
  node.addEventListener('pointercancel', onUp);
  return {
    update(next: { vertical?: boolean } = {}) { vertical = !!next.vertical; },
    destroy() {
      node.removeEventListener('pointerdown', onDown);
      node.removeEventListener('pointermove', onMove);
      node.removeEventListener('pointerup', onUp);
      node.removeEventListener('pointercancel', onUp);
    },
  };
}

/**
 * The day in the middle of a horizontally scrolling timeline — today at
 * first. `sync` after each scroll; `restore` after each re-layout (zoom, new
 * range, resize) puts that day back in the middle. `stickyWidth`: a column
 * pinned on the left over the timeline (the Timeline page's project names),
 * left out of the visible width.
 */
export function dayAnchor(today: Date) {
  const EPOCH = new Date(2000, 0, 1);
  let anchor = daysBetween(EPOCH, today) + 0.5;
  const half = (el: HTMLElement, stickyWidth: number) => Math.max(0, el.clientWidth - stickyWidth) / 2;
  return {
    sync(el: HTMLElement, range: TimelineRange, pxPerDay: number, stickyWidth = 0) {
      anchor = daysBetween(EPOCH, range.start) + (el.scrollLeft + half(el, stickyWidth)) / pxPerDay;
    },
    restore(el: HTMLElement, range: TimelineRange, pxPerDay: number, stickyWidth = 0, behavior: ScrollBehavior = 'auto') {
      const left = (anchor - daysBetween(EPOCH, range.start)) * pxPerDay - half(el, stickyWidth);
      el.scrollTo({ left: Math.max(0, left), behavior });
    },
    /** Puts `day` in the middle at the next `restore`. */
    set(day: Date) {
      anchor = daysBetween(EPOCH, day) + 0.5;
    },
  };
}
