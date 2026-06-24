import { useRef, useCallback } from 'react'
import './Timeline.css'

interface TimelineProps {
  timeline: any
  currentTime: number
  onSeek: (time: number) => void
  isPlaying: boolean
}

export default function Timeline({ timeline, currentTime, onSeek, isPlaying }: TimelineProps) {
  const duration = timeline.duration_ms || 30000
  const progress = duration > 0 ? (currentTime / duration) * 100 : 0
  const trackRef = useRef<HTMLDivElement>(null)
  const isDragging = useRef(false)

  const handleSeek = useCallback((clientX: number) => {
    if (!trackRef.current || duration === 0) return
    const rect = trackRef.current.getBoundingClientRect()
    const pct = Math.max(0, Math.min(1, (clientX - rect.left) / rect.width))
    onSeek(Math.floor(pct * duration))
  }, [duration, onSeek])

  const handleMouseDown = (e: React.MouseEvent) => {
    isDragging.current = true
    handleSeek(e.clientX)
  }

  const handleMouseMove = (e: React.MouseEvent) => {
    if (isDragging.current) {
      handleSeek(e.clientX)
    }
  }

  const handleMouseUp = () => {
    isDragging.current = false
  }

  // Group events by type for track display
  const eventTracks: Record<string, any[]> = {}
  timeline.events?.forEach((ev: any) => {
    const type = ev.event_type || 'unknown'
    if (!eventTracks[type]) eventTracks[type] = []
    eventTracks[type].push(ev)
  })

  const formatTime = (ms: number) => {
    const s = Math.floor(ms / 1000)
    const m = Math.floor(s / 60)
    return `${m}:${(s % 60).toString().padStart(2, '0')}`
  }

  return (
    <div className="timeline">
      <div className="timeline-ruler">
        <span className="timeline-time-current">{formatTime(currentTime)}</span>
        <div className="timeline-ruler-marks">
          {Array.from({ length: 10 }).map((_, i) => (
            <span key={i} className="timeline-ruler-mark">
              {formatTime((duration / 10) * i)}
            </span>
          ))}
        </div>
        <span className="timeline-time-duration">{formatTime(duration)}</span>
      </div>

      <div 
        ref={trackRef}
        className="timeline-track-container"
        onMouseDown={handleMouseDown}
        onMouseMove={handleMouseMove}
        onMouseUp={handleMouseUp}
        onMouseLeave={handleMouseUp}
      >
        <div className="timeline-track">
          <div className="timeline-progress" style={{ width: `${progress}%` }} />
          <div className="timeline-playhead" style={{ left: `${progress}%` }} />

          {timeline.effects?.map((effect: any, i: number) => {
            const left = duration > 0 ? (effect.start_ms / duration) * 100 : 0
            const width = duration > 0 ? ((effect.end_ms - effect.start_ms) / duration) * 100 : 0
            return (
              <div
                key={i}
                className={`timeline-effect ${effect.effect_type}`}
                style={{ left: `${left}%`, width: `${width}%` }}
                title={`${effect.effect_type}: ${formatTime(effect.start_ms)} - ${formatTime(effect.end_ms)}`}
              />
            )
          })}

          {timeline.captions?.map((cap: any, i: number) => {
            const left = duration > 0 ? (cap.start_ms / duration) * 100 : 0
            const width = duration > 0 ? ((cap.end_ms - cap.start_ms) / duration) * 100 : 0
            return (
              <div
                key={`cap-${i}`}
                className="timeline-caption"
                style={{ left: `${left}%`, width: `${width}%` }}
                title={cap.text}
              />
            )
          })}
        </div>
      </div>

      <div className="timeline-labels">
        {timeline.tracks?.map((track: any) => (
          <div key={track.id} className="timeline-track-label">
            <span className="timeline-track-dot" />
            {track.name}
          </div>
        ))}
        {Object.keys(eventTracks).map(type => (
          <div key={type} className="timeline-track-label timeline-track-label-event">
            <span className="timeline-track-dot timeline-track-dot-event" />
            {type} ({eventTracks[type].length})
          </div>
        ))}
      </div>
    </div>
  )
}
