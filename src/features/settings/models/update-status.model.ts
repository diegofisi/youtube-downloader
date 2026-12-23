export interface ComponentUpdate {
  /** Empty when the installed version is unknown. */
  current: string;
  latest: string;
  available: boolean;
}

export interface UpdateStatus {
  app: ComponentUpdate;
  ytdlp: ComponentUpdate;
}
