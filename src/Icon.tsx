const paths = {
  sun: <><circle cx="12" cy="12" r="4"/><path d="M12 2v2m0 16v2M2 12h2m16 0h2M5 5l1.5 1.5m11 11L19 19M5 19l1.5-1.5m11-11L19 5"/></>,
  moon: <path d="M20.7 14.1A9 9 0 0 1 9.9 3.3a9 9 0 1 0 10.8 10.8Z"/>,
  themeAuto: <><circle cx="12" cy="12" r="9"/><path fill="currentColor" stroke="none" d="M12 3a9 9 0 0 1 0 18Z"/></>,
  folder: <path d="M3 7V5a1 1 0 0 1 1-1h5l2 2h8a1 1 0 0 1 1 1v2M3 7v11a1 1 0 0 0 1 1h15a1 1 0 0 0 1-.8L22 10H6l-2 8" />,
  download: <path d="M12 3v12m-5-5 5 5 5-5M4 15v5h16v-5"/>,
  retry: <path d="M4 10a8 8 0 1 1 1 7M4 4v6h6"/>,
  refresh: <path d="M20 10a8 8 0 0 0-14-3L4 10m0-6v6h6m-6 4a8 8 0 0 0 14 3l2-3m0 6v-6h-6" />,
  search: <><circle cx="11" cy="11" r="7"/><path d="m20 20-3.8-3.8"/></>,
  close: <path d="m6 6 12 12M18 6 6 18" />,
  play: <path fill="currentColor" d="M7 4.5v15L19.5 12z" />,
  pause: <path strokeWidth="4" d="M8.5 5.5v13m7-13v13" />,
  next: <path fill="currentColor" d="M5 5v14l11-7zM19 5v14" />,
  prev: <path fill="currentColor" d="M19 5v14L8 12zM5 5v14" />,
  sequential: <path d="M3 6h13M3 12h11M3 18h8m7-3 3 3-3 3m-4-3h7" />,
  list_loop: <path d="m15 2 3 3-3 3M3 11V9a4 4 0 0 1 4-4h11M9 22l-3-3 3-3m12-3v2a4 4 0 0 1-4 4H6" />,
  single_loop: <path d="m15 2 3 3-3 3M3 11V9a4 4 0 0 1 4-4h11M9 22l-3-3 3-3m12-3v2a4 4 0 0 1-4 4H6m4.5-9 2-1v6" />,
  shuffle: <path d="M3 6h2c5 0 8 12 13 12h3m-3-3 3 3-3 3M3 18h2c2 0 3.5-2 4.5-3.5m5-6C16 6.5 17 6 18 6h3m-3-3 3 3-3 3" />,
  volume: <path d="M3 9h4l5-4v14l-5-4H3zM16 9a4.5 4.5 0 0 1 0 6m3-9a9 9 0 0 1 0 12" />,
  mute: <path d="M3 9h4l5-4v14l-5-4H3zM16 10l5 5m0-5-5 5" />,
  wave: <path d="M2 12c1.3 0 2 2.8 3.3 2.8 1.5 0 2.2-10 3.9-10 1.6 0 4 14.4 5.6 14.4 1.7 0 2.4-10 3.9-10 1.3 0 2 2.8 3.3 2.8" />,
  music: <><path d="M9 18V5l12-2v13M9 9l12-2"/><ellipse cx="6" cy="18" rx="3" ry="2.6"/><ellipse cx="18" cy="16" rx="3" ry="2.6"/></>,
  alert: <><circle cx="12" cy="12" r="9"/><path d="M12 7v6m0 3v.2"/></>,
}

export function Icon({ name, size = 18 }: { name: keyof typeof paths; size?: number }) {
  return <svg width={size} height={size} viewBox="0 0 24 24" fill="none" stroke="currentColor"
    strokeWidth="1.8" strokeLinecap="round" strokeLinejoin="round" aria-hidden="true">
    {paths[name]}
  </svg>
}
