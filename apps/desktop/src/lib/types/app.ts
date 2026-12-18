export type AppInfo = {
  version: string;
  dbSchemaVersion: number;
  /** Hanya untuk ditampilkan. */
  dataDir: string;
};

export type ModuleKey =
  'finance' | 'tasks' | 'calendar' | 'accounts' | 'developer' | 'aiUsage' | 'assistant' | 'health';

export type ModuleStatusDTO = {
  key: ModuleKey;
  enabled: boolean;
  state: 'ok' | 'needsAuth' | 'offline' | 'error' | 'unsupported';
  lastSyncAt: string | null;
};

export type DbStatus = 'ok' | 'locked' | 'error';

export type AppStatus = {
  db: DbStatus;
  modules: ModuleStatusDTO[];
};
