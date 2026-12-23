import { useMutation } from '@tanstack/react-query';
import { invoke } from '@/shared/lib/tauri';
import type { UpdateStatus } from '../../models/update-status.model';
import { toUpdateStatus, type UpdateStatusDTOResponse } from './check-updates.dto';

/** Manual check against GitHub releases (network round-trips: never a background query). */
export function useCheckUpdates() {
  return useMutation<UpdateStatus, Error>({
    mutationFn: async () => toUpdateStatus(await invoke<UpdateStatusDTOResponse>('check_updates')),
  });
}
