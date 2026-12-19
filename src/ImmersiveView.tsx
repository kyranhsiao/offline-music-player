import { useLayoutEffect, useRef, type ReactNode, type RefObject } from 'react'
import { Icon } from './Icon'
import type { Track } from './types'

type Props = {
  open: boolean
  onClose: () => void
  trigger: RefObject<HTMLButtonElement | null>
  track?: Track
  details?: string
  artwork: string | null
  playing: boolean
  timeline: ReactNode
  controls: ReactNode
}

export function ImmersiveView({ open, onClose, trigger, track, details, artwork, playing, timeline, controls }: Props) {
  const dialog = useRef<HTMLDivElement>(null)
  const wasOpen = useRef(false)
  useLayoutEffect(() => {
    if (open) dialog.current?.focus({ preventScroll: true })
    else if (wasOpen.current) trigger.current?.focus({ preventScroll: true })
    wasOpen.current = open
    if (!open) return

    // WebKit can skip buttons during native Tab navigation.
    function cycleFocus(e: KeyboardEvent) {
      if (e.key !== 'Tab' || e.defaultPrevented || e.metaKey || e.ctrlKey || e.altKey || !dialog.current) return
      const items = Array.from(dialog.current.querySelectorAll<HTMLElement>('button:enabled, input:enabled'))
      const dismiss = document.querySelector<HTMLButtonElement>('aside[data-immersive="true"] button')
      if (dismiss) items.push(dismiss)
      const index = items.findIndex(item => item === document.activeElement)
      const next = e.shiftKey ? (index <= 0 ? items.length - 1 : index - 1) : (index + 1) % items.length
      e.preventDefault()
      items[next].focus({ preventScroll: true })
    }
    document.addEventListener('keydown', cycleFocus)
    return () => document.removeEventListener('keydown', cycleFocus)
  }, [open, trigger])

  return <div ref={dialog} className="immersive" role="dialog" aria-modal="true" aria-label="沉浸播放模式"
    data-state={open ? 'open' : 'closed'} inert={!open} aria-hidden={!open} tabIndex={-1}>
    {artwork ? <img className="immersive-wash" src={artwork} alt="" draggable={false}/>
      : <div className="ambient" aria-hidden="true"><i/><i/><i/></div>}
    <div className="immersive-content">
      <button type="button" className="hero-art" data-playing={playing}
        aria-label="退出沉浸模式" title="点击封面退出沉浸模式 (Esc)" onClick={onClose}>
        <span className="cover-media">
          {artwork ? <img key={track?.id} src={artwork} alt="" draggable={false}/> : <Icon name="wave" size={84}/>}
        </span>
      </button>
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
