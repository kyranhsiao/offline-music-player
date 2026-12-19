import { useEffect, useMemo, useState } from 'react'
import { invoke } from '@tauri-apps/api/core'
import { isTauri, type TrackLyrics } from './types'

export function useLyrics(trackId: string | null, scanId: number): TrackLyrics | null {
  const cache = useMemo(() => new Map<string, TrackLyrics | null>(), [])
  const key = isTauri && trackId ? `${scanId}\0${trackId}` : null
  const [current, setCurrent] = useState<{ key: string; lyrics: TrackLyrics | null }>()

  useEffect(() => {
    if (!key) return
    const cached = cache.get(key)
    if (cached !== undefined) {
      cache.delete(key)
      cache.set(key, cached)
      return
    }
    let live = true
    void invoke<TrackLyrics | null>('get_track_lyrics', { trackId }).then(lyrics => {
      if (!live) return
      cache.set(key, lyrics)
      if (cache.size > 24) cache.delete(cache.keys().next().value!)
      setCurrent({ key, lyrics })
    }).catch(() => {})
    return () => { live = false }
  }, [key, trackId, cache])

  return key ? (current?.key === key ? current.lyrics : cache.get(key) ?? null) : null
}
