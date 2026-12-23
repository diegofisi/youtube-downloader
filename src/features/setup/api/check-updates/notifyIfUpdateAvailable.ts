import { toast } from 'sonner';
import { invoke } from '@/shared/lib/tauri';
import { t } from '@/shared/lib/messages/t';

/** Mirror of Rust `UpdateStatus` (camelCase serde); setup only needs the flags. */
interface UpdateStatusDTOResponse {
  app: { available: boolean };
  ytdlp: { available: boolean };
}

let checked = false;

/** Once per app run: point the user at Ajustes when an update is waiting. Never blocks. */
export function notifyIfUpdateAvailable(onOpen: () => void): void {
  if (checked) return;
  checked = true;
  invoke<UpdateStatusDTOResponse>('check_updates')
    .then(({ app, ytdlp }) => {
      if (!app.available && !ytdlp.available) return;
      toast.info(t.setup.updateAvailableTitle(), {
        description: t.setup.updateAvailableBody(),
        duration: 12000,
        action: { label: t.setup.updateAvailableAction(), onClick: onOpen },
      });
    })
    .catch(() => {
      /* offline or rate-limited: Ajustes still offers the manual check */
    });
}
