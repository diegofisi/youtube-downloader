import { useCallback, useState } from 'react';
import { toast } from 'sonner';
import { errorText } from '@/shared/lib/error-text';
import { t } from '@/shared/lib/messages/t';
import { useTauriEvent } from '@/shared/hooks/useTauriEvent';
import { useCheckUpdates } from '../api/check-updates/useCheckUpdates';
import { useInstallAppUpdate } from '../api/install-app-update/useInstallAppUpdate';
import { useUpdateYtdlp } from '../api/update-ytdlp/useUpdateYtdlp';
import type { SetupProgress } from '../models/setup-progress.model';

export function useUpdates() {
  const { mutate: check, data: status, isPending: checking } = useCheckUpdates();
  const { mutateAsync: updateYtdlp, isPending: updatingYtdlp } = useUpdateYtdlp();
  const { mutateAsync: installApp, isPending: installingApp } = useInstallAppUpdate();
  const [progress, setProgress] = useState<SetupProgress | null>(null);
  const updating = updatingYtdlp || installingApp;

  // The backend reports downloads with the same event as the initial setup.
  useTauriEvent<SetupProgress>('setup-progress', setProgress);

  const onCheck = useCallback(() => {
    check(undefined, {
      onError: (e) => toast.error(t.settings.updatesCheckError(), { description: errorText(e) }),
    });
  }, [check]);

  const onUpdate = useCallback(async () => {
    if (!status || updating) return;
    setProgress(null);
    try {
      if (status.ytdlp.available) await updateYtdlp();
      // Last on purpose: it closes the app.
      if (status.app.available) await installApp();
      toast.success(t.settings.updateDoneToast());
    } catch (e) {
      toast.error(t.settings.updateErrorToast(), { description: errorText(e) });
    }
    setProgress(null);
    onCheck();
  }, [status, updating, updateYtdlp, installApp, onCheck]);

  return { status, checking, updating, progress, onCheck, onUpdate: () => void onUpdate() };
}
