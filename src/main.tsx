import { useCallback, useEffect, useLayoutEffect, useMemo, useRef, useState, type CSSProperties } from 'react'
import { createRoot } from 'react-dom/client'
import { Channel, invoke } from '@tauri-apps/api/core'
import { listen } from '@tauri-apps/api/event'
import { Icon } from './Icon'
import { PlayerBar } from './PlayerBar'
import { TrackTable } from './TrackTable'
import { useArtwork } from './artwork'
import { useLyrics } from './lyrics'
import { filterTracks, parseSearchTerms } from './search'
import {
  desktopOnly, formatDirectory, formatError, isTauri, themes,
  type ImmersiveStage, type InitialState, type Playback, type PlayerError, type ScanEvent, type Send, type Theme, type Track,
} from './types'
import './style.css'

const idle: Playback = {
  playing: false, track_id: null, playback_id: 0, seq: 0, position_ms: 0, duration_ms: null,
  can_next: false, can_prev: false, mode: 'sequential', volume: 0.8, muted: false,
}

const themeLabels = { system: '跟随系统', light: '浅色', dark: '深色' }
const themeIcons = { system: 'themeAuto', light: 'sun', dark: 'moon' } as const

function Appearance({ theme, onTheme }: { theme: Theme; onTheme: (next: Theme) => void }) {
  const next = themes[(themes.indexOf(theme) + 1) % themes.length]
  const label = `外观：${themeLabels[theme]}，切换到${themeLabels[next]}`
  return <button className="theme" title={label} aria-label={label} onClick={() => onTheme(next)}>
    <Icon name={themeIcons[theme]}/>
  </button>
}

const motion = window.matchMedia('(prefers-reduced-motion: reduce)')

function useImmersive(hasTrack: boolean, hasLyrics: boolean) {
  const [stage, setStage] = useState<ImmersiveStage>('closed')
  const [reduced, setReduced] = useState(motion.matches)

  useEffect(() => {
    const update = () => setReduced(motion.matches)
    motion.addEventListener('change', update)
    return () => motion.removeEventListener('change', update)
  }, [])

  useLayoutEffect(() => {
    if (stage === 'closed') return
    if (!hasTrack) {
      setStage('closed')
      return
    }
    if (reduced) {
      setStage(hasLyrics ? 'expanded' : 'centered')
      return
    }
    let timer: number | undefined
    if (stage === 'centered' && hasLyrics) {
      timer = window.setTimeout(() => setStage('expanded'), 320)
    } else if (stage === 'expanded' && !hasLyrics) {
      // Allow a fast IPC reply to replace lyrics without folding between tracks.
      timer = window.setTimeout(() => setStage('centered'), 60)
    }
    return () => window.clearTimeout(timer)
  }, [stage, hasTrack, hasLyrics, reduced])

  const close = useCallback(() => setStage('closed'), [])
  const open = () => setStage(reduced && hasLyrics ? 'expanded' : 'centered')
  return { stage, open, close, reduced }
}

function App() {
  const [theme, setTheme] = useState<Theme>(() => {
    try {
      const stored = localStorage.getItem('theme')
      return themes.find(v => v === stored) ?? 'system'
    } catch {
      return 'system'
    }
  })
  useLayoutEffect(() => {
    document.documentElement.dataset.theme = theme
    try {
      localStorage.setItem('theme', theme)
    } catch {
      // Keep the preference in memory when storage is unavailable.
    }
  }, [theme])
  const themeChanged = useRef(false)

  const [directory, setDirectory] = useState<string | null>(null)
  const prevDirectory = useRef<string | null>(null)
  const [tracks, setTracks] = useState<Track[]>([])
  const [query, setQuery] = useState('')
  const searchRef = useRef<HTMLInputElement>(null)
  const tableRef = useRef<{ focusFirst: () => void }>(null)
  const searchTerms = useMemo(() => parseSearchTerms(query), [query])
  const filteredTracks = useMemo(() => filterTracks(tracks, searchTerms), [tracks, searchTerms])
  const clearAndFocus = useCallback(() => {
    setQuery('')
    searchRef.current?.focus()
  }, [])
  const [state, setState] = useState(idle)
  const [progress, setProgress] = useState<number | null>(null)
  const [error, setError] = useState('')
  const [picking, setPicking] = useState(false)
  const [scanId, setScanId] = useState(0)
  const { url, colors } = useArtwork(state.track_id, scanId)
  const lyrics = useLyrics(state.track_id, scanId)
  const generation = useRef(0)
  const indices = useRef(new Map<string, number>())
  // A seek reply and its state event can arrive in either order.
  const onPlayback = useCallback((snapshot: Playback) => {
    setState(prev => snapshot.seq > prev.seq ? snapshot : prev)
  }, [])
  const send: Send = useCallback((command, args) => {
    if (!isTauri) return setError(desktopOnly)
    void invoke(command, args).catch(e => setError(formatError(e)))
  }, [])

  function changeTheme(next: Theme) {
    themeChanged.current = true
    setTheme(next)
    if (isTauri) send('set_theme', { theme: next })
  }

  const replace = useCallback((path: string | null, items: Track[]) => {
    if (path !== prevDirectory.current || !items.length) setQuery('')
    prevDirectory.current = path
    indices.current = new Map(items.map((track, i) => [track.id, i]))
    setDirectory(path)
    setTracks(items)
  }, [])

  const scan = useCallback(async (path: string) => {
    if (!isTauri) return setError(desktopOnly)
    const request = ++generation.current
    setProgress(0)
    setError('')
    let current: number | undefined
    const onEvent = new Channel<ScanEvent>()
    onEvent.onmessage = event => {
      if (request !== generation.current) return
      if (event.type === 'started') {
        current = event.scan_id
        setScanId(current)
        replace(event.directory, event.tracks)
      } else if (event.scan_id === current) {
        if (event.type === 'finished') {
          setProgress(null)
        } else {
          const lookup = indices.current
          setTracks(before => {
            const updated = before.slice()
            for (const patch of event.patches) {
              const i = lookup.get(patch.id)
              if (i !== undefined) updated[i] = { ...updated[i], ...patch, meta_loaded: true }
            }
            return updated
          })
          setProgress(n => (n ?? 0) + event.patches.length)
        }
      }
    }
    try {
      await invoke('scan_directory', { directory: path, onEvent })
    } catch (e) {
      if (request === generation.current) {
        setProgress(null)
        setError(formatError(e, '扫描目录失败，请检查目录权限后重试。'))
      }
    }
  }, [replace])

  const pick = useCallback(async () => {
    if (!isTauri) return setError(desktopOnly)
    setPicking(true)
    try {
      const path = await invoke<string | null>('pick_directory')
      if (path) void scan(path)
    } catch (e) {
      setError(formatError(e, '无法打开目录，请重新选择。'))
    } finally {
      setPicking(false)
    }
  }, [scan])

  useEffect(() => {
    if (!isTauri) return
    const mark = (id: string, failed: boolean) => {
      const index = indices.current.get(id)
      if (index === undefined) return
      setTracks(before => {
        if (before[index]?.id !== id || before[index].unplayable === failed) return before
        const updated = before.slice()
        updated[index] = { ...before[index], unplayable: failed }
        return updated
      })
    }
    const subscriptions = Promise.all([
      listen<Playback>('playback:state', ({ payload }) => {
        onPlayback(payload)
        if (payload.playing && payload.track_id) mark(payload.track_id, false)
      }),
      listen<PlayerError>('playback:error', ({ payload }) => {
        setError(formatError(payload.message, '播放失败，请检查音频文件后重试。'))
        if (payload.track_id) mark(payload.track_id, true)
      }),
    ])
    let live = true
    async function restore() {
      await subscriptions
      const initial = await invoke<InitialState>('get_initial_state')
      if (!live) return
      if (!themeChanged.current && themes.includes(initial.theme)) setTheme(initial.theme)
      setState(prev => initial.playback.seq >= prev.seq ? initial.playback : prev)
      if (generation.current) return
      replace(initial.directory, initial.tracks)
      const path = initial.directory ?? initial.last_directory
      if (path && (!initial.tracks.length || initial.tracks.some(t => !t.meta_loaded))) void scan(path)
    }
    void restore().catch(e => setError(formatError(e, '无法恢复播放状态，请重新打开应用。')))
    return () => {
      live = false
      void subscriptions.then(all => all.forEach(off => off())).catch(() => {})
    }
  }, [scan, replace, onPlayback])

  const index = state.track_id ? indices.current.get(state.track_id) : undefined
  const track = index === undefined ? undefined : tracks[index]
  const { stage, open, close, reduced } = useImmersive(Boolean(track), Boolean(lyrics?.lines.length))
  const immersive = stage !== 'closed'

  useEffect(() => {
    function shortcuts(e: KeyboardEvent) {
      if (e.defaultPrevented || e.isComposing || e.altKey) return
      if (!immersive && e.key === 'Escape' && (query || document.activeElement === searchRef.current)) {
        e.preventDefault()
        if (query) setQuery('')
        else searchRef.current?.blur()
      } else if (!immersive && tracks.length && (e.metaKey || e.ctrlKey) && e.key.toLowerCase() === 'f') {
        e.preventDefault()
        searchRef.current?.focus()
        searchRef.current?.select()
      } else if (e.code === 'Space' && !e.metaKey && !e.ctrlKey) {
        if (e.target instanceof Element && e.target.closest('button,input,textarea,select,[contenteditable]')) return
        e.preventDefault()
        if (!e.repeat) send('toggle_play')
      } else if ((e.metaKey || e.ctrlKey) && ['ArrowLeft', 'ArrowRight'].includes(e.key)) {
        if (e.target instanceof Element && e.target.closest('input,textarea,[contenteditable]')) return
        e.preventDefault()
        send(e.key === 'ArrowLeft' ? 'prev_track' : 'next_track')
      }
    }
    window.addEventListener('keydown', shortcuts)
    return () => window.removeEventListener('keydown', shortcuts)
  }, [send, immersive, tracks.length, query])

  const displayDirectory = directory ? formatDirectory(directory) : null
  const scanning = progress !== null
  const ambient = colors ? {
    '--ambient-1': colors[0], '--ambient-2': colors[1], '--ambient-3': colors[2],
  } as CSSProperties : undefined
  return <>
    <div className="app-shell" data-immersive={immersive} inert={immersive}>
      <div className="ambient" aria-hidden="true" style={ambient}><i/><i/><i/></div>
      <header className="glass-surface">
        <button className="choose" onClick={pick} disabled={picking}><Icon name="folder" size={17}/>选择目录</button>
        <button className="refresh" title="刷新" aria-label="刷新" aria-busy={scanning}
          disabled={!directory} onClick={() => directory && scan(directory)}>
          <Icon name="refresh" size={16}/>
        </button>
        <span className="path" title={displayDirectory ?? undefined}>{displayDirectory ?? '尚未选择目录'}</span>
        {scanning && <span role="status" className="scanning">正在扫描{progress ? ' ' + progress : ''}</span>}
        <span className="count">{searchTerms.length > 0 && `${filteredTracks.length} / `}{tracks.length} 首</span>
        <div className="search" data-empty={!query || undefined} data-disabled={!tracks.length || undefined}>
          <Icon name="search" size={14}/>
          <input ref={searchRef} type="search" value={query} disabled={!tracks.length}
            placeholder="搜索歌曲、歌手、专辑" aria-label="搜索歌曲、歌手或专辑" spellCheck={false} autoComplete="off"
            onChange={e => setQuery(e.target.value)} onKeyDown={e => {
              if (e.key !== 'ArrowDown' || e.nativeEvent.isComposing || !filteredTracks.length) return
              e.preventDefault()
              tableRef.current?.focusFirst()
            }}/>
          {query && tracks.length > 0 && <button type="button" className="search-clear" title="清除搜索" aria-label="清除搜索"
            onClick={clearAndFocus}><Icon name="close" size={13}/></button>}
        </div>
        <Appearance theme={theme} onTheme={changeTheme}/>
      </header>
      <span className="sr-only" role="status" aria-live="polite">
        {searchTerms.length ? filteredTracks.length ? `找到 ${filteredTracks.length} 首匹配歌曲` : '未找到匹配的歌曲' : ''}
      </span>
      <TrackTable ref={tableRef} tracks={filteredTracks} totalCount={tracks.length} query={query} searchTerms={searchTerms}
        onClearSearch={clearAndFocus} active={state.track_id} playing={state.playing} directory={directory}
        scanning={scanning} send={send} pick={pick} picking={picking}/>
      <PlayerBar state={state} onPlayback={onPlayback} track={track} artwork={url} lyrics={lyrics}
        stage={stage} reduced={reduced} onOpenImmersive={open} onCloseImmersive={close}
        disabled={!tracks.length} report={setError} send={send}/>
    </div>
    {error && <aside role="alert" className="glass-surface" data-immersive={immersive}><Icon name="alert"/><span>{error}</span>
      <button title="关闭" aria-label="关闭" onClick={() => setError('')}><Icon name="close" size={16}/></button></aside>}
  </>
}

createRoot(document.getElementById('root')!).render(<App/>)
