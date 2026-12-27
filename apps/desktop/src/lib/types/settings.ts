import type { ModuleKey } from './app';

export type Theme = 'system' | 'light' | 'dark';

export type SettingsDTO = {
  theme: Theme;
  autostart: boolean;
  startMinimizedToTray: boolean;
  closeToTray: boolean;
  defaultCurrencyCode: string;
  timezone: string;
  /** 1 = Senin, 7 = Minggu. */
  weekStartsOn: 1 | 7;
  modules: Record<ModuleKey, boolean>;
  notificationsShowContent: boolean;
};
