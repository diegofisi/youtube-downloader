import { DownloadIcon, Loader2Icon, RefreshCwIcon } from 'lucide-react';
import { Button } from '@/shared/components/ui/button';
import { t } from '@/shared/lib/messages/t';
import type { SetupProgress } from '../models/setup-progress.model';
import type { ComponentUpdate, UpdateStatus } from '../models/update-status.model';
import { SettingsRow } from './SettingsRow';
import { SettingsSection } from './SettingsSection';

interface UpdatesSectionProps {
  status?: UpdateStatus;
  checking: boolean;
  updating: boolean;
  progress: SetupProgress | null;
  onCheck: () => void;
  onUpdate: () => void;
}

const versionLine = (name: string, c: ComponentUpdate): string =>
  c.available ? `${name} ${c.current || '?'} → ${c.latest}` : `${name} ${c.current}`;

export const UpdatesSection = ({
  status,
  checking,
  updating,
  progress,
  onCheck,
  onUpdate,
}: UpdatesSectionProps) => {
  const available = status !== undefined && (status.app.available || status.ytdlp.available);
  const busy = checking || updating;

  const title = !status
    ? t.settings.updatesIdle()
    : available
      ? t.settings.updatesAvailable()
      : t.settings.updatesNone();
  const description = updating
    ? (progress?.message ?? t.settings.updating())
    : status
      ? `${versionLine('YouTube Downloader', status.app)} · ${versionLine('yt-dlp', status.ytdlp)}`
      : t.settings.updatesHint();

  return (
    <SettingsSection title={t.settings.updates()}>
      <SettingsRow title={title} description={description}>
        {available ? (
          <Button size="sm" className="h-8.5" disabled={busy} onClick={onUpdate}>
            {busy ? <Loader2Icon className="animate-spin" /> : <DownloadIcon />}
            {updating ? t.settings.updating() : t.settings.updateNow()}
          </Button>
        ) : (
          <Button variant="outline" size="sm" className="h-8.5" disabled={busy} onClick={onCheck}>
            <RefreshCwIcon className={checking ? 'animate-spin' : undefined} />
            {checking ? t.settings.checkingUpdates() : t.settings.checkUpdates()}
          </Button>
        )}
      </SettingsRow>
    </SettingsSection>
  );
};
