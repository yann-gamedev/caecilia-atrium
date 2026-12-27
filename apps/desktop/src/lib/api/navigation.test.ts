import { listen, type EventCallback } from '@tauri-apps/api/event';
import { expect, it, vi } from 'vitest';

import { onNavigate } from './navigation';

vi.mock('@tauri-apps/api/event', () => ({ listen: vi.fn() }));

it('meneruskan path dari event tray dan mengembalikan fungsi berhenti', async () => {
  const unlisten = vi.fn();
  const listenMock = vi.mocked(listen).mockResolvedValueOnce(unlisten);
  const navigate = vi.fn();

  await expect(onNavigate(navigate)).resolves.toBe(unlisten);

  const [event, handler] = listenMock.mock.calls[0] ?? [];
  expect(event).toBe('app://navigate');
  (handler as EventCallback<{ path: string }>)({
    event: 'app://navigate',
    id: 1,
    payload: { path: '/settings' },
  });
  expect(navigate).toHaveBeenCalledExactlyOnceWith('/settings');
});
