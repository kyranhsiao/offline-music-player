import type { Track } from './types'

export function parseSearchTerms(query: string): string[] {
  return [...new Set(query.trim().toLocaleLowerCase().split(/\s+/).filter(Boolean))]
}

// Each term can match a different field on the same track.
export function filterTracks(tracks: Track[], terms: string[]): Track[] {
  if (!terms.length) return tracks
  const keywords = terms.map(term => term.toLocaleLowerCase())
  return tracks.filter(track => {
    const fields = [track.title, track.artist ?? '', track.album ?? ''].map(value => value.toLocaleLowerCase())
    return keywords.every(term => fields.some(field => field.includes(term)))
  })
}

export function splitMatches(text: string, terms: string[]): Array<{ text: string; matched: boolean }> {
  if (!terms.length || !text) return [{ text, matched: false }]
  const pattern = [...terms].sort((a, b) => b.length - a.length)
    .map(term => term.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')).join('|')
  // Captured matches occupy odd positions, including when two matches touch.
  return text.split(new RegExp('(' + pattern + ')', 'giu'))
    .flatMap((part, i) => part ? [{ text: part, matched: i % 2 === 1 }] : [])
}
