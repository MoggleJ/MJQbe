/** Miroir de `mjq-core/src/features/remote` (sérialisation serde). */

export type RemoteKey =
  | 'up'
  | 'down'
  | 'left'
  | 'right'
  | 'ok'
  | 'back'
  | 'home'
  | 'volume_up'
  | 'volume_down'
  | 'mute';

export type Phase = 'listening' | 'proposed' | 'learning' | 'review' | 'complete' | 'saved' | 'failed';

export type Notice =
  | { kind: 'already_used'; key: RemoteKey }
  | { kind: 'other_remote' }
  | { kind: 'required' }
  | { kind: 'error'; message: string };

export interface SessionView {
  phase: Phase;
  brand: { id: string; name: string } | null;
  protocol: string | null;
  current: RemoteKey | null;
  current_required: boolean;
  remaining: RemoteKey[];
  learned: RemoteKey[];
  notice: Notice | null;
  presses: number;
}

export interface RemoteStatus {
  receiver: { receiver: boolean; device: string | null; simulated: boolean };
  profile: { name: string; protocol: string; keys: number } | null;
  session: SessionView | null;
}

export type Action = 'accept' | 'reject' | 'skip' | 'confirm' | 'restart';

/** Boutons de la télécommande simulée (`MockButton` côté Rust). */
export type MockButton = RemoteKey | 'other';
