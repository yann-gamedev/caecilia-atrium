import type { AppInfo, AppStatus } from '../types/app';
import { call } from './client';

export function getInfo(): Promise<AppInfo> {
  return call<AppInfo>('app_get_info');
}

export function getStatus(): Promise<AppStatus> {
  return call<AppStatus>('app_get_status');
}

/** Status untuk layar startup. Galat IPC dianggap DB tidak bisa dipakai. */
export async function getStartupStatus(): Promise<AppStatus> {
  try {
    return await getStatus();
  } catch {
    return { db: 'error', modules: [] };
  }
}
