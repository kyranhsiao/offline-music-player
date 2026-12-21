export type Track = {
  id: string
  file_name: string
  file_size?: number | null
  relative_path: string
  title: string
  artist: string | null
  album: string | null
  duration_ms: number | null
  meta_loaded: boolean
  unplayable: boolean
}

export type LyricLine = { time_ms: number | null; end_ms?: number | null; text: string }
export type TrackLyrics = { synced: boolean; lines: LyricLine[] }
export type TrackExtras = { artwork: string | null; lyrics: TrackLyrics | null }
export type ImmersiveStage = 'closed' | 'centered' | 'expanded'

type Metadata = Pick<Track, 'id' | 'title' | 'artist' | 'album' | 'duration_ms'>

export type ScanEvent = { scan_id: number } & (
  | { type: 'started'; directory: string; tracks: Track[] }
  | { type: 'metadata_batch'; patches: Metadata[] }
  | { type: 'finished' }
  | { type: 'cancelled' }
  | { type: 'failed'; message: string }
)

export const modes = ['sequential', 'list_loop', 'single_loop', 'shuffle'] as const
export type Mode = typeof modes[number]
export const themes = ['system', 'light', 'dark'] as const
export type Theme = typeof themes[number]

export type Position = {
  playback_id: number
  seq: number
  position_ms: number
  duration_ms: number | null
}

export type PlaybackPhase = 'idle' | 'opening' | 'playing' | 'paused' | 'seeking' | 'buffering' | 'storage_unavailable' | 'output_unavailable'
export const waiting = (phase: PlaybackPhase) => phase === 'opening' || phase === 'seeking' || phase === 'buffering'

export type Playback = Position & {
  phase: PlaybackPhase
  play_requested: boolean
  can_retry: boolean
  track_id: string | null
  playing: boolean
  mode: Mode
  volume: number
  muted: boolean
  can_prev: boolean
  can_next: boolean
}

export type InitialState = {
  last_directory: string | null
  theme: Theme
  directory: string | null
  tracks: Track[]
  playback: Playback
}

export type PlayerError = {
  message: string
  track_id: string | null
  kind: 'content' | 'file_missing' | 'permission_denied' | 'storage_unavailable' | 'output_unavailable' | 'internal'
  playback_id: number
  retryable: boolean
  os_code: number | null
}
export type Send = (command: string, args?: Record<string, unknown>) => void

export const isTauri = typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window
export const desktopOnly = '请在桌面应用 MusicPlayer 中使用本地播放功能。'

// Keep verbatim paths for IPC, but hide drive and UNC prefixes in the header.
export function formatDirectory(path: string): string {
  if (!path.startsWith('\\\\?\\')) return path
  const rest = path.slice(4)
  if (/^UNC\\/i.test(rest)) return '\\\\' + rest.slice(4)
  return /^[a-z]:(?:[\\/]|$)/i.test(rest) ? rest : path
}

export function formatError(error: unknown, fallback = '操作失败，请重试。'): string {
  const message = error instanceof Error ? error.message : error
  return typeof message === 'string' && /\p{Script=Han}/u.test(message) ? message : fallback
}

export function formatTime(ms: number | null) {
  if (ms == null) return '--:--'
  const total = Math.floor(ms / 1000)
  const minutes = Math.floor(total / 60)
  const pad = (v: number) => String(v).padStart(2, '0')
  return (minutes >= 60 ? Math.floor(minutes / 60) + ':' + pad(minutes % 60) : pad(minutes)) + ':' + pad(total % 60)
}
