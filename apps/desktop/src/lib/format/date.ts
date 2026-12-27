import { id } from '../i18n/id';

const defaultTimeZone = 'Asia/Jakarta';

const minute = 60_000;
const hour = 60 * minute;
const day = 24 * hour;

const shortDate = { day: 'numeric', month: 'short' } as const;
const longDate = { weekday: 'long', day: 'numeric', month: 'long', year: 'numeric' } as const;

function format(date: Date, options: Intl.DateTimeFormatOptions, timeZone: string): string {
  return new Intl.DateTimeFormat('id-ID', { ...options, timeZone }).format(date);
}

/** Tanggal bisnis tidak punya zona waktu, jadi dibaca dan diformat sebagai UTC. */
function parseBusinessDate(value: string): Date {
  const date = new Date(`${value}T00:00:00Z`);
  // `Date` menggeser tanggal seperti 30 Februari ke bulan berikutnya.
  if (Number.isNaN(date.getTime()) || date.toISOString().slice(0, 10) !== value) {
    throw new RangeError('Tanggal harus berformat YYYY-MM-DD.');
  }
  return date;
}

/** `2026-12-07` menjadi `7 Des`. */
export function formatDateShort(date: string): string {
  return format(parseBusinessDate(date), shortDate, 'UTC');
}

/** `2026-12-07` menjadi `Senin, 7 Desember 2026`. */
export function formatDateLong(date: string): string {
  return format(parseBusinessDate(date), longDate, 'UTC');
}

/** Waktu relatif (`2 jam lalu`) di bawah 7 hari; selain itu tanggal pendek. */
export function formatRelative(
  instant: string,
  { now = new Date(), timeZone = defaultTimeZone }: { now?: Date; timeZone?: string } = {},
): string {
  const date = new Date(instant);
  const elapsed = now.getTime() - date.getTime();

  if (Math.abs(elapsed) < minute) return id.time.justNow;
  if (elapsed > 0 && elapsed < hour) return id.time.minutesAgo(Math.floor(elapsed / minute));
  if (elapsed > 0 && elapsed < day) return id.time.hoursAgo(Math.floor(elapsed / hour));
  if (elapsed > 0 && elapsed < 7 * day) return id.time.daysAgo(Math.floor(elapsed / day));
  return format(date, shortDate, timeZone);
}
