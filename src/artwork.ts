import { useEffect, useMemo, useState } from 'react'
import { invoke } from '@tauri-apps/api/core'
import { isTauri } from './types'

type Colors = [string, string, string]
type Artwork = { url: string | null; colors: Colors | null }
const empty: Artwork = { url: null, colors: null }

function sample(image: HTMLImageElement): Colors | null {
  const canvas = document.createElement('canvas')
  canvas.width = canvas.height = 16
  const context = canvas.getContext('2d')
  if (!context) return null
  context.drawImage(image, 0, 0, 16, 16)
  const pixels = context.getImageData(0, 0, 16, 16).data
  const bands = Array.from({ length: 3 }, () => [0, 0, 0, 0])
  for (let i = 0; i < pixels.length; i += 4) {
    const [r, g, b, alpha] = pixels.subarray(i, i + 4)
    const weight = alpha * (24 + Math.max(r, g, b) - Math.min(r, g, b))
    const band = bands[Math.floor(i * 3 / pixels.length)]
    band[0] += weight * r
    band[1] += weight * g
    band[2] += weight * b
    band[3] += weight
  }
  const total = bands.reduce((a, b) => a.map((sum, i) => sum + b[i]))
  if (!total[3]) return null

  // Keep neutral covers on the default palette and lift the sampled midtones.
  if (bands.every(band => {
    const [r, g, b, weight] = band
    return Math.max(r, g, b) - Math.min(r, g, b) <= weight * 10
  })) return null

  function tint(band: number[]) {
    const rgb = [0, 1, 2].map(i => (band[i] * 2 + total[i]) / (band[3] * 2 + total[3]))
    const high = Math.max(...rgb)
    const low = Math.min(...rgb)
    const mid = (high + low) / 2
    const lightness = Math.min(176, Math.max(142, mid))
    const scale = Math.min(1.3, 124 / Math.max(1, high - low))
    return 'rgb(' + rgb.map(c => Math.round(lightness + (c - mid) * scale)).join(', ') + ')'
  }
  return [tint(bands[0]), tint(bands[1]), tint(bands[2])]
}

async function load(trackId: string): Promise<Artwork> {
  if (!isTauri) return empty
  const url = await invoke<string | null>('get_track_artwork', { trackId })
  if (!url) return empty
  const image = new Image()
  image.src = url
  await image.decode()
  return { url, colors: sample(image) }
}

export function useArtwork(trackId: string | null, scanId: number): Artwork {
  const cache = useMemo(() => new Map<string, Promise<Artwork>>(), [scanId])
  const [current, setCurrent] = useState<{ id: string; scanId: number; art: Artwork }>()
  useEffect(() => {
    if (!trackId) return
    let live = true
    const request = cache.get(trackId) ?? load(trackId).catch(() => empty)
    cache.delete(trackId)
    cache.set(trackId, request)
    if (cache.size > 24) cache.delete(cache.keys().next().value!)
    void request.then(art => {
      if (live) setCurrent({ id: trackId, scanId, art })
    })
    return () => { live = false }
  }, [trackId, scanId, cache])
  return current?.id === trackId && current.scanId === scanId ? current.art : empty
}
