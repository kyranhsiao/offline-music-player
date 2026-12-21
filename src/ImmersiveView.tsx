import { memo, useCallback, useLayoutEffect, useMemo, useRef, useState, type ReactNode, type RefObject } from 'react'
import defaultCover from './assets/default-cover.svg'
import type { ImmersiveStage, LyricLine, Track, TrackLyrics } from './types'

type Props = {
  stage: ImmersiveStage
  reduced: boolean
  duration: number | null
  previewing: boolean
  onClose: () => void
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
  hint: ReactNode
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
  dialog: RefObject<HTMLDivElement | null>
}

const LyricsPanel = memo(function LyricsPanel({
  lyrics, trackId, active, open, dialog, onSeek, elapsed, duration, playing, reduced,
}: LyricsProps) {
  const panel = useRef<HTMLDivElement>(null)
  const resume = useRef<number | undefined>(undefined)
  const initial = useRef(true)

  const activeLine = useRef<HTMLButtonElement>(null)
  const anchor = useRef<{ trackId?: string; line: LyricLine; ms: number; at: number } | null>(null)

  // Closing stops the clock but keeps the last painted phrase through the fade.
  useLayoutEffect(() => {
    const node = activeLine.current
    return () => { node?.style.removeProperty('--lyric-p') }
  }, [active, lyrics, trackId, reduced])

  useLayoutEffect(() => {
    const node = activeLine.current
    if (!node || reduced || active < 0 || !open) {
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
    return () => cancelAnimationFrame(frame)
  }, [active, lyrics, trackId, elapsed, duration, open, playing, reduced])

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
      node.scrollTo({ top: node.scrollTop, behavior: 'instant' })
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
  stage, reduced, onClose, trigger, track, details, artwork, lyrics, elapsed, duration, previewing,
  onSeek, playing, timeline, controls, hint,
}: Props) {
  const open = stage !== 'closed'
  const dialog = useRef<HTMLDivElement>(null)
  const wasOpen = useRef(false)
  const [resizable, setResizable] = useState(false)

  const [layout, setLayout] = useState<'centered' | 'expanded'>('centered')
  if (stage !== 'closed' && layout !== stage) setLayout(stage)

  // Pin in-flight transitions before disabling them, including a click during a track switch.
  const frozen = useRef<HTMLElement[]>([])
  const close = useCallback(() => {
    const nodes = dialog.current?.querySelectorAll<HTMLElement>(
      '.immersive-content, .hero-slot, .hero-art, .lyrics-panel, .immersive-player')
    const snapshots = Array.from(nodes ?? [], node => {
      const { transform, opacity, width, height } = getComputedStyle(node)
      return { node, transform, opacity, width, height }
    }).filter(({ node }) => node.matches('.hero-art') || node.getAnimations().length)
    for (const { node, ...style } of snapshots) {
      Object.assign(node.style, style, { transitionProperty: 'none' })
      frozen.current.push(node)
    }
    onClose()
  }, [onClose])

  // Keep outgoing lyrics through a solo transition or a direct exit.
  const [previous, setPrevious] = useState<TrackLyrics | null>(null)
  useLayoutEffect(() => {
    if (reduced || (open && !wasOpen.current && !lyrics?.lines.length)) return setPrevious(null)
    if (open && lyrics?.lines.length) return setPrevious(lyrics)
    if (previous && (!open || stage === 'centered')) {
      const timer = window.setTimeout(() => setPrevious(null), open ? 360 : 400)
      return () => window.clearTimeout(timer)
    }
  }, [lyrics, open, stage, reduced, previous])

  useLayoutEffect(() => {
    if (open) {
      for (const node of frozen.current) {
        for (const key of ['transform', 'opacity', 'width', 'height', 'transition-property']) node.style.removeProperty(key)
      }
      frozen.current = []
      dialog.current?.focus({ preventScroll: true })
    } else if (wasOpen.current) trigger.current?.focus({ preventScroll: true })
    wasOpen.current = open
    if (!open) {
      setResizable(false)
      return
    }

    // Paint the new centered layout once before enabling size transitions.
    let frame = requestAnimationFrame(() => {
      frame = requestAnimationFrame(() => setResizable(true))
    })

    // WebKit can skip buttons during native Tab navigation.
    function shortcuts(e: KeyboardEvent) {
      if (e.key === 'Escape' && !e.defaultPrevented && !e.isComposing && !e.altKey) {
        e.preventDefault()
        close()
        return
      }
      if (e.key !== 'Tab' || e.defaultPrevented || e.metaKey || e.ctrlKey || e.altKey || !dialog.current) return
      const items = Array.from(dialog.current.querySelectorAll<HTMLElement>('button:enabled:not([tabindex="-1"]), input:enabled, [tabindex="0"]'))
      items.push(...document.querySelectorAll<HTMLButtonElement>('aside[data-immersive="true"] button:enabled'))
      const index = items.findIndex(item => item === document.activeElement)
      const next = e.shiftKey ? (index <= 0 ? items.length - 1 : index - 1) : (index + 1) % items.length
      e.preventDefault()
      items[next].focus({ preventScroll: true })
    }
    window.addEventListener('keydown', shortcuts)
    return () => {
      cancelAnimationFrame(frame)
      window.removeEventListener('keydown', shortcuts)
    }
  }, [open, trigger, close])

  const shown = lyrics?.lines.length ? lyrics : previous
  const cover = <button type="button" className="hero-art" data-playing={playing && !previewing}
    aria-label="退出沉浸模式" title="点击封面退出沉浸模式 (Esc)" onClick={close}>
    <span className="cover-media">
      <img key={artwork ? track?.id : 'default'} src={artwork ?? defaultCover} alt="" draggable={false}/>
    </span>
  </button>

  return <div ref={dialog} className="immersive" role="dialog" aria-modal="true" aria-label="沉浸播放模式"
    data-stage={stage} data-layout={layout} data-lyrics={Boolean(shown)}
    data-returning-solo={layout === 'centered' && shown !== lyrics}
    data-state={open ? 'open' : 'closed'} data-resizable={open && resizable} inert={!open} aria-hidden={!open} tabIndex={-1}>
    {artwork ? <img className="immersive-wash" src={artwork} alt="" draggable={false}/>
      : <div className="ambient" aria-hidden="true"><i/><i/><i/></div>}
    <div className="immersive-content">
      <div className="immersive-stage">
        {shown && <LyricsPanel lyrics={shown} trackId={track?.id} active={currentLine(shown, elapsed)}
          open={stage === 'expanded' && shown === lyrics} dialog={dialog} onSeek={onSeek}
          elapsed={elapsed} duration={duration} playing={playing && !previewing} reduced={reduced}/>}
        <div className="hero-slot">{cover}</div>
      </div>
      <div className="immersive-player">
        <div className="immersive-meta">
          <h2 title={track?.title}>{track?.title}</h2>
          <p title={details}>{details}</p>
          {hint}
        </div>
        {timeline}
        <div className="immersive-controls">{controls}</div>
      </div>
    </div>
  </div>
}
