/** Arah uang. Nominal transaksi disimpan positif, jadi tandanya berasal dari sini. */
export type MoneyTone = 'positive' | 'negative' | 'neutral';

export type FormatMoneyOptions = {
  /** Tampilkan `+` atau `−`. Tanpa opsi ini, hanya nominal negatif yang diberi tanda. */
  signed?: boolean;
  /** Menentukan tanda saat `signed`, menggantikan tanda nominalnya. */
  tone?: MoneyTone;
};

const signs = { positive: '+', negative: '−', neutral: '' } as const;

/** Format integer minor unit, misalnya `Rp 1.250.000` atau `US$12,50`. */
export function formatMoney(
  amountMinor: number | bigint,
  currency: string,
  exponent: number,
  { signed = false, tone }: FormatMoneyOptions = {},
): string {
  // BigInt() menolak pecahan, dan nominal dipisah sebagai string agar tidak melewati float.
  const amount = BigInt(amountMinor);
  const digits = (amount < 0n ? -amount : amount).toString().padStart(exponent + 1, '0');
  const split = digits.length - exponent;
  const decimal = `${digits.slice(0, split)}.${digits.slice(split)}0` as `${number}`;

  const text = new Intl.NumberFormat('id-ID', {
    style: 'currency',
    currency,
    minimumFractionDigits: exponent,
    maximumFractionDigits: exponent,
  })
    .format(decimal)
    .replace(/\u00a0/g, ' ');

  const amountTone = amount > 0n ? 'positive' : amount < 0n ? 'negative' : 'neutral';
  if (signed) return signs[tone ?? amountTone] + text;
  return amount < 0n ? signs.negative + text : text;
}
