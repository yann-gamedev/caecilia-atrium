import type { Attachment } from 'svelte/attachments';

/** Bagian elemen yang menentukan urutan Tab. `checked` hanya ada pada input. */
type Stop = { type?: string; name?: string; checked?: boolean };

const FOCUSABLE =
  'a[href], button:enabled, input:enabled, select:enabled, textarea:enabled, [tabindex]';

/** Trap yang sedang terbuka. Hanya yang teratas yang menangani keyboard. */
const open: HTMLElement[] = [];

function sameGroup(a: Stop, b: Stop): boolean {
  return a.type === 'radio' && b.type === 'radio' && !!a.name && a.name === b.name;
}

/** Tab berhenti sekali per grup radio: di yang terpilih, atau di yang pertama. */
export function tabStops<T extends Stop>(elements: T[]): T[] {
  return elements.filter((element) => {
    if (element.type !== 'radio' || !element.name) return true;
    const group = elements.filter((other) => sameGroup(element, other));
    return element === (group.find((radio) => radio.checked) ?? group[0]);
  });
}

/** Tujuan fokus saat Tab ditekan, atau `null` jika browser boleh memindahkannya sendiri. */
export function wrapTarget<T extends Stop>(
  stops: T[],
  active: Stop | null,
  backwards: boolean,
): T | null {
  const index = active ? stops.findIndex((stop) => stop === active || sameGroup(stop, active)) : -1;
  const first = stops[0] ?? null;
  const last = stops.at(-1) ?? null;
  if (index === -1) return backwards ? last : first;
  if (backwards) return index === 0 ? last : null;
  return index === stops.length - 1 ? first : null;
}

function stopsIn(node: HTMLElement): (HTMLElement & Stop)[] {
  const elements = [...node.querySelectorAll<HTMLElement & Stop>(FOCUSABLE)];
  return tabStops(elements.filter((element) => element.tabIndex >= 0 && element.checkVisibility()));
}

/**
 * Mengunci fokus di dalam `node`, memanggil `onescape` saat Esc, dan mengembalikan fokus ke
 * pemicunya saat dilepas. `node` harus punya `tabindex="-1"`.
 */
export function focusTrap(onescape: () => void): Attachment<HTMLElement> {
  return (node) => {
    const trigger = document.activeElement;

    // Listener di document, karena fokus bisa jatuh ke body saat elemen aktif hilang atau nonaktif.
    const onkeydown = (event: KeyboardEvent) => {
      if (event.defaultPrevented || event.isComposing || open.at(-1) !== node) return;
      if (event.key === 'Escape') {
        event.preventDefault();
        onescape();
      } else if (event.key === 'Tab') {
        const stops = stopsIn(node);
        const target = wrapTarget(
          stops,
          document.activeElement as (HTMLElement & Stop) | null,
          event.shiftKey,
        );
        if (target || stops.length === 0) {
          event.preventDefault();
          (target ?? node).focus();
        }
      }
    };

    open.push(node);
    document.addEventListener('keydown', onkeydown);
    // Tombol tutup bukan awal yang berguna, jadi dilewati.
    (stopsIn(node).find((element) => !('dismiss' in element.dataset)) ?? node).focus();

    return () => {
      const wasTop = open.at(-1) === node;
      open.splice(open.indexOf(node), 1);
      document.removeEventListener('keydown', onkeydown);
      if (wasTop && trigger instanceof HTMLElement && trigger.isConnected) trigger.focus();
    };
  };
}
