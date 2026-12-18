import type { AppInfo, AppStatus, DbStatus } from '../types/app';
import { call } from './client';

export function getInfo(): Promise<AppInfo> {
  return call<AppInfo>('app_get_info');
}

export function getStatus(): Promise<AppStatus> {
  return call<AppStatus>('app_get_status');
}

/** Status DB untuk layar startup. Galat IPC dianggap DB tidak bisa dipakai. */
export async function getStartupDbStatus(): Promise<DbStatus> {
  try {
    return (await getStatus()).db;
  } catch {
    return 'error';
  }
}
