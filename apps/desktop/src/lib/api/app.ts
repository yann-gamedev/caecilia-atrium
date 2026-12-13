import type { AppInfo } from '../types/app';
import { call } from './client';

export function getInfo(): Promise<AppInfo> {
  return call<AppInfo>('app_get_info');
}
