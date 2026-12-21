import { memo, useCallback, useEffect, useRef, useState, type CSSProperties } from 'react'
import { createPortal } from 'react-dom'
import { invoke } from '@tauri-apps/api/core'
import { listen } from '@tauri-apps/api/event'
import { ImmersiveView } from './ImmersiveView'
import { Icon } from './Icon'
import defaultCover from './assets/default-cover.svg'
import {
  desktopOnly, formatError, formatTime, isTauri, modes, waiting,
  type ImmersiveStage, type Playback, type Position, type Send, type Track, type TrackLyrics,
} from './types'

const labels = { sequential: '顺序播放', list_loop: '列表循环', single_loop: '单曲循环', shuffle: '随机播放' }

// Keep the closing frame intact while subsequent ticks update only the dock.
const ImmersiveDialog = memo(ImmersiveView, (prev, next) => prev.stage === 'closed' && next.stage === 'closed')

function fill(value: number, max: number) {
  return { '--fill': (max ? Math.min(100, value * 100 / max) : 0) + '%' } as CSSProperties
}

// Captured pointers can move without native range updates in WebKit.
function positionAt(input: HTMLInputElement, clientX: number): number {
  const { left, width } = input.getBoundingClientRect()
  const size = parseFloat(getComputedStyle(input).getPropertyValue('--thumb-size'))
  const thumb = Number.isFinite(size) ? size : 13
  const fraction = (clientX - left - thumb / 2) / Math.max(1, width - thumb)
  return Math.round(Math.max(0, Math.min(1, fraction)) * Number(input.max))
}

type Props = {
  state: Playback
  onPlayback: (snapshot: Playback) => void
  track?: Track
  artwork: string | null
  lyrics: TrackLyrics | null
  send: Send
  report: (message: string) => void
  disabled: boolean
  stage: ImmersiveStage
  reduced: boolean
  onOpenImmersive: () => void
  onCloseImmersive: () => void
}

export function PlayerBar({
  state, onPlayback, track, artwork, lyrics, send, report, disabled, stage, reduced,
  onOpenImmersive, onCloseImmersive,
}: Props) {
  const trigger = useRef<HTMLButtonElement>(null)
  const [tick, setTick] = useState<Position>(state)
  const [preview, setPreview] = useState<number | null>(null)
  const [volume, setVolume] = useState<number | null>(null)
  const dragging = useRef(false)
  const dragTarget = useRef<number | null>(null)
  const seekRequest = useRef(0)
  const position = tick.playback_id === state.playback_id && tick.seq > state.seq ? tick : state
  const duration = track ? position.duration_ms : null
  const elapsed = track ? (preview ?? position.position_ms) : 0

  useEffect(() => {
    if (!isTauri) return
    const off = listen<Position>('playback:position', ({ payload }) => {
      setTick(prev => payload.seq > prev.seq ? payload : prev)
    }).catch(() => {})
    return () => { void off.then(unlisten => unlisten?.()).catch(() => {}) }
  }, [])

  useEffect(() => {
    dragging.current = false
    dragTarget.current = null
    setPreview(null)
  }, [state.playback_id])

  const seek = useCallback(async (ms: number) => {
    if (!isTauri) return report(desktopOnly)
    const request = ++seekRequest.current
    setPreview(ms)
    try {
      const result = await invoke<Playback>('seek_track', { positionMs: ms, playbackId: state.playback_id })
      onPlayback(result)
    } catch (e) {
      report(formatError(e, '无法调整播放进度，请重试。'))
    } finally {
      if (request === seekRequest.current && !dragging.current) setPreview(null)
    }
  }, [state.playback_id, onPlayback, report])

  function cancelSeek() {
    if (!dragging.current) return
    dragging.current = false
    dragTarget.current = null
    setPreview(null)
  }

  const isWaiting = waiting(state.phase)
  const [delayed, setDelayed] = useState(false)
  useEffect(() => {
    if (!isWaiting) return setDelayed(false)
    const timer = window.setTimeout(() => setDelayed(true), 300)
    return () => window.clearTimeout(timer)
  }, [isWaiting])
  const cancel = () => {
    void invoke<Playback>('cancel_playback', { playbackId: state.playback_id })
      .then(onPlayback).catch(e => report(formatError(e)))
  }
  const hint = delayed && isWaiting && <span role="status" className="scanning buffering">
    正在缓冲…<button onClick={cancel}>取消</button>
  </span>
  const pause = state.play_requested && (state.phase === 'playing' || isWaiting)
  const mode = state.mode
  const changeMode = () => send('set_play_mode', { mode: modes[(modes.indexOf(mode) + 1) % modes.length] })
  const level = volume ?? state.volume
  const details = track && ([track.artist, track.album].filter(Boolean).join(' · ') || track.file_name)
  const controls = <>
    <button className="glass-control" title="上一首" aria-label="上一首" disabled={!state.can_prev} onClick={() => send('prev_track')}><Icon name="prev"/></button>
    <button title={pause ? '暂停' : '播放'} aria-label={pause ? '暂停' : '播放'}
      className="play" disabled={disabled} onClick={() => send('toggle_play')}>
      <Icon name={pause ? 'pause' : 'play'} size={20}/>
    </button>
    <button className="glass-control" title="下一首" aria-label="下一首" disabled={!state.can_next} onClick={() => send('next_track')}><Icon name="next"/></button>
  </>
  const timeline = <div className="timeline">
    <span>{formatTime(elapsed)}</span>
    <input type="range" aria-label="播放进度" min="0" max={duration || 1} step="1"
      aria-valuetext={`${formatTime(elapsed)} / ${formatTime(duration)}`}
      disabled={!track || !duration} value={elapsed} style={fill(elapsed, duration ?? 0)}
      onPointerDown={e => {
        if (!e.isPrimary || e.button !== 0) return
        const input = e.currentTarget
        dragging.current = true
        const ms = positionAt(input, e.clientX)
        dragTarget.current = ms
        setPreview(ms)
        try {
          input.setPointerCapture(e.pointerId)
          // WebKit otherwise blurs a keyboard-focused slider during pointerdown.
          e.preventDefault()
          input.focus({ preventScroll: true })
        } catch {}
      }}
      onPointerMove={e => {
        if (!dragging.current || !e.isPrimary) return
        const ms = positionAt(e.currentTarget, e.clientX)
        if (ms === dragTarget.current) return
        dragTarget.current = ms
        setPreview(ms)
      }}
      onChange={e => {
        if (!dragging.current) void seek(e.currentTarget.valueAsNumber)
      }}
      onPointerUp={e => {
        if (!dragging.current || !e.isPrimary) return
        dragging.current = false
        const ms = positionAt(e.currentTarget, e.clientX)
        dragTarget.current = null
        void seek(ms)
      }}
      onPointerCancel={cancelSeek} onLostPointerCapture={cancelSeek} onBlur={cancelSeek}/>
    <span>{formatTime(duration)}</span>
  </div>

  return <>
    <footer className="glass-surface">
      <section className="now">
        {track ? <button type="button" ref={trigger} className="art art-trigger"
          aria-label="进入沉浸模式" title="进入沉浸模式" aria-expanded={stage !== 'closed'} onClick={onOpenImmersive}>
          <span className="cover-media">
            <img key={artwork ? track.id : 'default'} src={artwork ?? defaultCover} alt="" draggable={false}/>
          </span>
        </button> : <span className="art"><Icon name="music" size={24}/></span>}
        <div>
          <strong title={track?.title}>{track?.title ?? '未在播放'}</strong>
          {track && <small title={details}>{details}</small>}
          {hint}
        </div>
      </section>
      <section className="transport">
        <div className="controls">
          <button title={labels[mode]} aria-label={labels[mode]} className={'mode ' + mode} onClick={changeMode}><Icon name={mode}/></button>
          {controls}
        </div>
        {timeline}
      </section>
      <section className="volume">
        <button title={state.muted ? '取消静音' : '静音'} aria-label={state.muted ? '取消静音' : '静音'}
          onClick={() => send('set_muted', { muted: !state.muted })}>
          <Icon name={state.muted || !level ? 'mute' : 'volume'}/>
        </button>
        <input type="range" aria-label="音量" min="0" max="1" step="0.01" value={level} style={fill(level, 1)}
          aria-valuetext={state.muted ? '已静音' : `${Math.round(level * 100)}%`}
          onChange={e => {
            const value = e.currentTarget.valueAsNumber
            if (e.currentTarget.matches(':active')) setVolume(value)
            send('set_volume', { volume: value })
          }}
          onPointerUp={() => setVolume(null)} onPointerCancel={() => setVolume(null)}
          onLostPointerCapture={() => setVolume(null)} onBlur={() => setVolume(null)}/>
      </section>
    </footer>
    {createPortal(<ImmersiveDialog stage={stage} reduced={reduced} onClose={onCloseImmersive} trigger={trigger}
      track={track} details={details} artwork={artwork} playing={state.phase === 'playing'} hint={hint}
      lyrics={lyrics} elapsed={elapsed} duration={duration} previewing={preview !== null} onSeek={seek}
      timeline={timeline} controls={controls}/>, document.body)}
  </>
}
