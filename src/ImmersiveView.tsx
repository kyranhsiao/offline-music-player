import { memo, useLayoutEffect, useMemo, useRef, useState, type ReactNode, type RefObject } from 'react'
import { Icon } from './Icon'
import type { ImmersiveStage, LyricLine, Track, TrackLyrics } from './types'

type Props = {
  stage: ImmersiveStage
  reduced: boolean
  duration: number | null
  previewing: boolean
  onClose: () => void
  onCollapsed: () => void
  trigger: RefObject<HTMLButtonElement | null>
  track?: Track
  details?: string
  artwork: string | null
  lyrics: TrackLyrics | null
  elapsed: number
  onSeek: (ms: number) => void
  playing: boolean
  timeline: ReactNode
  controls: ReactNode
}

function currentLine(lyrics: TrackLyrics, elapsed: number) {
  if (!lyrics.synced) return -1
  let low = 0
  let high = lyrics.lines.length
  while (low < high) {
    const mid = Math.floor((low + high) / 2)
    if ((lyrics.lines[mid].time_ms ?? Infinity) <= elapsed) low = mid + 1
    else high = mid
  }
  return low - 1
}

function follow(panel: HTMLElement, smooth: boolean) {
  const line = panel.querySelector<HTMLElement>('[data-state="active"]')
  const top = line ? line.offsetTop + line.offsetHeight / 2 - panel.clientHeight * .42 : 0
  const animate = smooth && !window.matchMedia('(prefers-reduced-motion: reduce)').matches
  panel.scrollTo({ top, behavior: animate ? 'smooth' : 'auto' })
}

function lineWindow(lines: LyricLine[], active: number, duration: number | null) {
  const line = lines[active]
  const start = line.time_ms ?? 0
  const end = line.end_ms ?? lines[active + 1]?.time_ms ??
    (duration && duration > start ? Math.min(duration, start + 8000) : start + 5000)
  return { start, span: Math.max(250, end - start) }
}

type LyricsProps = Pick<Props, 'elapsed' | 'duration' | 'playing' | 'reduced' | 'onSeek'> & {
  lyrics: TrackLyrics
  trackId?: string
  active: number
  open: boolean
  live: boolean
  dialog: RefObject<HTMLDivElement | null>
}

const LyricsPanel = memo(function LyricsPanel({
  lyrics, trackId, active, open, live, dialog, onSeek, elapsed, duration, playing, reduced,
}: LyricsProps) {
  const panel = useRef<HTMLDivElement>(null)
  const resume = useRef<number | undefined>(undefined)
  const initial = useRef(true)

  const activeLine = useRef<HTMLButtonElement>(null)
  const anchor = useRef<{ trackId?: string; line: LyricLine; ms: number; at: number } | null>(null)

  useLayoutEffect(() => {
    const node = activeLine.current
    if (!node || reduced || active < 0 || !live) {
      anchor.current = null
      return
    }
    const { start, span } = lineWindow(lyrics.lines, active, duration)
    const line = lyrics.lines[active]
    const at = performance.now()
    const previous = anchor.current
    let ms = elapsed
    // Absorb small clock drift only during uninterrupted playback of this line.
    if (playing && previous && previous.trackId === trackId && previous.line === line) {
      const interpolated = previous.ms + (at - previous.at)
      if (interpolated > elapsed && interpolated - elapsed < 60) ms = interpolated
    }
    anchor.current = playing ? { trackId, line, ms, at } : null
    let frame = 0
    const draw = (now: number) => {
      const position = ms + Math.max(0, now - at)
      const progress = Math.max(0, Math.min(1, (position - start) / span))
      node.style.setProperty('--lyric-p', (-7 + progress * 115).toFixed(2) + '%')
      if (playing && progress < 1) frame = requestAnimationFrame(draw)
    }
    draw(at)
    return () => {
      cancelAnimationFrame(frame)
      node.style.removeProperty('--lyric-p')
    }
  }, [active, lyrics, trackId, elapsed, duration, live, playing, reduced])

  function clearPause() {
    window.clearTimeout(resume.current)
    resume.current = undefined
  }

  function pause() {
    if (!lyrics.synced) return
    clearPause()
    resume.current = window.setTimeout(() => {
      resume.current = undefined
      if (panel.current) follow(panel.current, true)
    }, 3500)
  }

  useLayoutEffect(() => {
    if (!open || !panel.current) return
    initial.current = true
    const node = panel.current
    const observer = new ResizeObserver(() => {
      if (lyrics.synced && resume.current === undefined) follow(node, false)
    })
    observer.observe(node)
    return () => {
      clearPause()
      observer.disconnect()
    }
  }, [open, lyrics])

  useLayoutEffect(() => {
    if (!open || !panel.current || resume.current !== undefined) return
    follow(panel.current, !initial.current)
    initial.current = false
  }, [active, open, lyrics])

  // Playback ticks move only the active line's gradient.
  const rows = useMemo(() => {
    function select(ms: number) {
      clearPause()
      onSeek(ms)
      dialog.current?.focus({ preventScroll: true })
      if (panel.current && lyrics.lines[active]?.time_ms === ms) follow(panel.current, true)
    }
    return lyrics.lines.map(({ time_ms, text }, i) =>
      lyrics.synced && time_ms !== null
        ? <button type="button" className="lyric-line" key={time_ms} tabIndex={-1}
            ref={i === active ? activeLine : null}
            data-state={i === active ? 'active' : 'inactive'} aria-current={i === active ? 'true' : undefined}
            data-near={active < 0 ? i < 3 : Math.abs(i - active) === 1}
            onClick={() => select(time_ms)}><span className="lyric-text">{text}</span></button>
        : <p className="lyric-line" key={i}>{text}</p>)
  }, [lyrics, active, onSeek, dialog])

  return <div className="lyrics-panel" ref={panel} role="region" aria-label="歌词" tabIndex={open ? 0 : -1}
    aria-hidden={!open} inert={!open}
    onWheel={pause} onPointerDown={pause} onTouchStart={pause}
    onScroll={() => { if (resume.current !== undefined) pause() }}
    onKeyDown={e => {
      if (['ArrowUp', 'ArrowDown', 'PageUp', 'PageDown', 'Home', 'End'].includes(e.key)) pause()
    }}>
    <div className="lyrics-list" data-intro={active < 0}>
      {rows}
    </div>
  </div>
})

export function ImmersiveView({
  stage, reduced, onClose, onCollapsed, trigger, track, details, artwork, lyrics, elapsed, duration, previewing,
  onSeek, playing, timeline, controls,
}: Props) {
  const open = stage !== 'closed'
  const dialog = useRef<HTMLDivElement>(null)
  const slot = useRef<HTMLDivElement>(null)
  const wasOpen = useRef(false)
  const [resizable, setResizable] = useState(false)

  useLayoutEffect(() => {
    const node = slot.current
    if (!node || stage !== 'collapsing') return
    // Paint the centered cover before starting the dialog fade.
    let frame = 0
    function settled(event: TransitionEvent) {
      if (event.target !== node || event.propertyName !== 'transform') return
      frame = requestAnimationFrame(() => { frame = requestAnimationFrame(onCollapsed) })
    }
    node.addEventListener('transitionend', settled)
    const fallback = window.setTimeout(onCollapsed, 460)
    return () => {
      node.removeEventListener('transitionend', settled)
      cancelAnimationFrame(frame)
      window.clearTimeout(fallback)
    }
  }, [stage, onCollapsed])

  useLayoutEffect(() => {
    if (open) dialog.current?.focus({ preventScroll: true })
    else if (wasOpen.current) trigger.current?.focus({ preventScroll: true })
    wasOpen.current = open
    if (!open) {
      setResizable(false)
      return
    }

    // The memoized closed dialog may still have the preceding track's size.
    const frame = requestAnimationFrame(() => setResizable(true))

    // WebKit can skip buttons during native Tab navigation.
    function cycleFocus(e: KeyboardEvent) {
      if (e.key !== 'Tab' || e.defaultPrevented || e.metaKey || e.ctrlKey || e.altKey || !dialog.current) return
      const items = Array.from(dialog.current.querySelectorAll<HTMLElement>('button:enabled:not([tabindex="-1"]), input:enabled, [tabindex="0"]'))
      const dismiss = document.querySelector<HTMLButtonElement>('aside[data-immersive="true"] button')
      if (dismiss) items.push(dismiss)
      const index = items.findIndex(item => item === document.activeElement)
      const next = e.shiftKey ? (index <= 0 ? items.length - 1 : index - 1) : (index + 1) % items.length
      e.preventDefault()
      items[next].focus({ preventScroll: true })
    }
    document.addEventListener('keydown', cycleFocus)
    return () => {
      cancelAnimationFrame(frame)
      document.removeEventListener('keydown', cycleFocus)
    }
  }, [open, trigger])

  // Keep the outgoing panel until its cover has returned to center.
  const [previous, setPrevious] = useState<TrackLyrics | null>(null)
  useLayoutEffect(() => {
    if (!open || reduced) return setPrevious(null)
    if (lyrics?.lines.length) return setPrevious(lyrics)
    if (stage === 'centered') {
      const timer = window.setTimeout(() => setPrevious(null), 360)
      return () => window.clearTimeout(timer)
    }
  }, [lyrics, open, stage, reduced])
  const shown = lyrics?.lines.length ? lyrics : previous
  const cover = <button type="button" className="hero-art" data-playing={playing}
    aria-label="退出沉浸模式" title="点击封面退出沉浸模式 (Esc)" onClick={onClose}>
    <span className="cover-media">
      {artwork ? <img key={track?.id} src={artwork} alt="" draggable={false}/> : <Icon name="wave" size={84}/>}
    </span>
  </button>

  return <div ref={dialog} className="immersive" role="dialog" aria-modal="true" aria-label="沉浸播放模式"
    data-stage={stage} data-lyrics={Boolean(shown)} data-returning-solo={stage === 'centered' && shown !== lyrics}
    data-state={open ? 'open' : 'closed'} data-resizable={open && resizable} inert={!open} aria-hidden={!open} tabIndex={-1}>
    {artwork ? <img className="immersive-wash" src={artwork} alt="" draggable={false}/>
      : <div className="ambient" aria-hidden="true"><i/><i/><i/></div>}
    <div className="immersive-content">
      <div className="immersive-stage">
        {shown && <LyricsPanel lyrics={shown} trackId={track?.id} active={currentLine(shown, elapsed)}
          live={shown === lyrics && (stage === 'expanded' || stage === 'collapsing')}
          open={stage === 'expanded' && shown === lyrics} dialog={dialog} onSeek={onSeek}
          elapsed={elapsed} duration={duration} playing={playing && !previewing} reduced={reduced}/>}
        <div className="hero-slot" ref={slot}>{cover}</div>
      </div>
      <div className="immersive-player">
        <div className="immersive-meta">
          <h2 title={track?.title}>{track?.title}</h2>
          <p title={details}>{details}</p>
        </div>
        {timeline}
        <div className="immersive-controls">{controls}</div>
      </div>
    </div>
  </div>
}
