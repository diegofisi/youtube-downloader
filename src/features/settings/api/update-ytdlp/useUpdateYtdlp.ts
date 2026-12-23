import { useMutation, useQueryClient } from '@tanstack/react-query';
import { invoke } from '@/shared/lib/tauri';

export function useUpdateYtdlp() {
  const queryClient = useQueryClient();
  return useMutation<void, Error>({
    mutationFn: () => invoke<void>('update_ytdlp'),
    onSettled: () => void queryClient.invalidateQueries({ queryKey: ['settings', 'dependencies'] }),
  });
}
