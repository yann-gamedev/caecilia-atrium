export type CurrencyDTO = {
  currencyCode: string;
  /** Jumlah digit desimal mata uang (IDR: 0, USD: 2). */
  minorUnitExponent: number;
  displayName: string;
  isActive: boolean;
};
