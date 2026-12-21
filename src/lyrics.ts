import { useEffect, useMemo, useState } from 'react'
import { invoke } from '@tauri-apps/api/core'
import { loadArtwork } from './artwork'
import { isTauri, type TrackExtras } from './types'

type Extras = Awaited<ReturnType<typeof loadArtwork>> & Pick<TrackExtras, 'lyrics'>
const empty: Extras = { url: null, colors: null, lyrics: null }

async function load(trackId: string): Promise<Extras> {
  const { artwork, lyrics } = await invoke<TrackExtras>('get_track_extras', { trackId })
  const art = await loadArtwork(artwork).catch(() => ({ url: null, colors: null }))
  return { ...art, lyrics }
}

export function useTrackExtras(trackId: string | null, scanId: number, recoveryEpoch: number): Extras {
  const cache = useMemo(() => new Map<string, Extras>(), [scanId])
  const [current, setCurrent] = useState<{ id: string; scanId: number; data: Extras }>()
  useEffect(() => {
    if (!isTauri || !trackId) return
    let live = true
    const apply = (data: Extras) => {
      if (!live) return
      cache.delete(trackId)
      cache.set(trackId, data)
      if (cache.size > 24) cache.delete(cache.keys().next().value!)
      setCurrent({ id: trackId, scanId, data })
    }
    const cached = cache.get(trackId)
    if (cached) apply(cached)
    else void load(trackId).then(apply).catch(() => {
      if (live) setCurrent({ id: trackId, scanId, data: empty })
    })
    return () => { live = false }
  }, [trackId, scanId, cache, recoveryEpoch])
  return current?.id === trackId && current.scanId === scanId ? current.data : empty
}
