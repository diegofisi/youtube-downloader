import type { ComponentUpdate, UpdateStatus } from '../../models/update-status.model';

interface ComponentUpdateDTO {
  current: string;
  latest: string;
  available: boolean;
}

/** Mirror of Rust `UpdateStatus` (camelCase serde). */
export interface UpdateStatusDTOResponse {
  app: ComponentUpdateDTO;
  ytdlp: ComponentUpdateDTO;
}

const toComponentUpdate = (dto: ComponentUpdateDTO): ComponentUpdate => ({
  current: dto.current,
  latest: dto.latest,
  available: dto.available,
});

export const toUpdateStatus = (dto: UpdateStatusDTOResponse): UpdateStatus => ({
  app: toComponentUpdate(dto.app),
  ytdlp: toComponentUpdate(dto.ytdlp),
});
