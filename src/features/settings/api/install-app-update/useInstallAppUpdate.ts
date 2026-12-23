import { useMutation } from '@tanstack/react-query';
import { invoke } from '@/shared/lib/tauri';

/** On success the app closes and the installer reopens it: nothing to refresh here. */
export function useInstallAppUpdate() {
  return useMutation<void, Error>({
    mutationFn: () => invoke<void>('install_app_update'),
  });
}
