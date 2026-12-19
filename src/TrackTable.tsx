import { memo, useCallback, useLayoutEffect, useRef, useState, type CSSProperties } from 'react'
import { Icon } from './Icon'
import { formatTime, type Track, type Send } from './types'

const rowHeight = 46

type Props = {
  tracks: Track[]
  active: string | null
  playing: boolean
  send: Send
  directory: string | null
  scanning: boolean
  pick: () => void
  picking: boolean
}

const Row = memo(function Row({ track, number, active, playing, send }: {
  track: Track; number: number; active: boolean; playing: boolean; send: Send
}) {
  const play = () => send('play_track', { trackId: track.id })
  return <div role="row" aria-rowindex={number + 1} aria-current={active || undefined} tabIndex={0}
    className={'columns row' + (active ? ' active' : '') + (track.unplayable ? ' failed' : '')}
    onClick={play} onKeyDown={e => { if (e.key === 'Enter') play() }} title={track.relative_path}>
    <span role="cell" className="index">
      {track.unplayable ? <span role="img" aria-label="无法播放"><Icon name="alert" size={16}/></span>
        : !active ? <><span>{number}</span><Icon name="play" size={13}/></>
        : playing ? <span role="img" className="equalizer" aria-label="正在播放"><i/><i/><i/></span>
        : <span role="img" aria-label="已暂停"><Icon name="pause" size={16}/></span>}
    </span>
    <span role="cell" className="title">{track.title}</span>
    <span role="cell">{track.artist ?? '—'}</span>
    <span role="cell">{track.album ?? '—'}</span>
    <span role="cell" className="time">{formatTime(track.duration_ms)}</span>
  </div>
})

export const TrackTable = memo(function TrackTable({ tracks, active, playing, send, directory, scanning, pick, picking }: Props) {
  const table = useRef<HTMLDivElement>(null)
  const rows = useRef<HTMLDivElement>(null)
  const [view, setView] = useState({ first: 0, end: 0, above: false, below: false, gutter: 0 })
  // Window long playlists without coupling scroll or metadata work to the playback clock.
  const measure = useCallback(() => {
    const node = table.current
    if (!node) return
    const offset = node.scrollTop - (rows.current?.offsetTop ?? 0)
    const first = Math.max(0, Math.floor(offset / rowHeight) - 6)
    const end = Math.min(tracks.length, Math.ceil((offset + node.clientHeight) / rowHeight) + 6)
    const above = node.scrollTop > 2
    const below = node.scrollHeight - node.clientHeight - node.scrollTop > 2
    const gutter = node.offsetWidth - node.clientWidth
    setView(prev => prev.first === first && prev.end === end && prev.above === above
      && prev.below === below && prev.gutter === gutter ? prev : { first, end, above, below, gutter })
  }, [tracks.length])

  useLayoutEffect(() => { if (table.current) table.current.scrollTop = 0 }, [directory])
  useLayoutEffect(() => {
    if (!table.current) return
    measure()
    const observer = new ResizeObserver(measure)
    observer.observe(table.current)
    return () => observer.disconnect()
  }, [measure, directory])

  const { first, end, above, below, gutter } = view
  if (!tracks.length) return <main>
    <div className="empty">
      <div className="record"><Icon name="wave" size={38}/></div>
      <h1>{scanning ? '正在读取目录' : directory ? '目录中没有可播放的歌曲' : '选择目录，开始听歌'}</h1>
      <p>{scanning ? '正在查找音频文件…' : directory ? '支持 MP3、M4A、FLAC、WAV、Ogg 和 Opus' : '子目录中的歌曲也会加入歌单'}</p>
      {!directory && !scanning && <button className="choose" onClick={pick} disabled={picking}>
        <Icon name="folder"/>选择目录
      </button>}
    </div>
  </main>
  return <main className="table-stage">
    <h1 className="sr-only">歌单</h1>
    <div role="table" className="table-frame" aria-label="歌单" aria-rowcount={tracks.length + 1}>
      <div role="row" aria-rowindex={1} className="columns headings" data-scrolled={above} style={{ right: gutter }}>
        {['#', '歌曲名', '歌手', '专辑', '时长'].map(label => <span role="columnheader" key={label}>{label}</span>)}
      </div>
      <div ref={table} role="presentation" className="table-scroll"
        style={{ '--row-height': rowHeight + 'px' } as CSSProperties} onScroll={measure}>
        <div role="rowgroup" ref={rows} style={{ height: tracks.length * rowHeight, paddingTop: first * rowHeight }}>
          {tracks.slice(first, end).map((track, i) =>
            <Row key={track.id} track={track} number={first + i + 1} send={send}
              active={active === track.id} playing={active === track.id && playing}/>)}
        </div>
      </div>
    </div>
    <div className="edge top" aria-hidden="true" data-scrolled={above}/>
    <div className="edge bottom" aria-hidden="true" data-scrolled={below}/>
  </main>
})
