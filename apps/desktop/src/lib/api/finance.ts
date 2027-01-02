import type { CurrencyDTO } from '../types/finance';
import { call } from './client';

/** Semua mata uang, termasuk yang nonaktif. */
export function listCurrencies(): Promise<CurrencyDTO[]> {
  return call<CurrencyDTO[]>('finance_list_currencies');
}
