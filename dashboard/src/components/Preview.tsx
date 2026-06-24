import { useState, useEffect } from 'react'
import './Preview.css'

interface PreviewProps {
  timeline: any
  currentTime: number
  isPlaying: boolean
  onTogglePlay: () => void
}

export default function Preview({ timeline, currentTime, isPlaying, onTogglePlay }: PreviewProps) {
  const duration = timeline.duration_ms || 30000
  const progress = duration > 0 ? (currentTime / duration) * 100 : 0

  // Find current event for display
  const currentEvent = timeline.events?.find((e: any, i: number) => {
    const next = timeline.events[i + 1]
    return e.timestamp_ms <= currentTime && (!next || next.timestamp_ms > currentTime)
  })

  const formatTime = (ms: number) => {
    const s = Math.floor(ms / 1000)
    const m = Math.floor(s / 60)
    return `${m}:${(s % 60).toString().padStart(2, '0')}`
  }

  return (
    <div className="preview">
      <div className="preview-screen">
        {timeline.source_type === 'terminal' && currentEvent ? (
          <div className="preview-terminal">
            <pre className="preview-terminal-content">
              {currentEvent.data?.data || ''}
            </pre>
          </div>
        ) : timeline.source_type === 'browser' ? (
          <div className="preview-browser">
            <div className="preview-browser-bar">
              <div className="preview-browser-dots">
                <span />
                <span />
                <span />
              </div>
              <div className="preview-browser-url">Browser Capture</div>
            </div>
            <div className="preview-browser-content">
              <div className="preview-browser-placeholder">
                <span>🌐</span>
                <p>Browser preview rendering</p>
                <small>Export to view full video</small>
              </div>
            </div>
          </div>
        ) : (
          <div className="preview-placeholder">
            <div className="preview-icon">
              {timeline.source_type === 'browser' ? '🌐' : '💻'}
            </div>
            <p className="preview-text">
              {timeline.source_type === 'browser' 
                ? 'Browser capture preview' 
                : 'Terminal capture preview'}
            </p>
          </div>
        )}
      </div>

      <div className="preview-controls">
        <button className="preview-btn" onClick={() => {}} title="Previous event">⏮</button>
        <button 
          className="preview-btn preview-play" 
          onClick={onTogglePlay}
          title={isPlaying ? 'Pause (Space)' : 'Play (Space)'}
        >
          {isPlaying ? '⏸' : '▶'}
        </button>
        <button className="preview-btn" onClick={() => {}} title="Next event">⏭</button>

        <div 
          className="preview-scrubber"
          onClick={e => {
            // This would need to be wired up via props
          }}
        >
          <div className="preview-progress" style={{ width: `${progress}%` }} />
          <div className="preview-progress-handle" style={{ left: `${progress}%` }} />
        </div>

        <span className="preview-time">
          {formatTime(currentTime)} / {formatTime(duration)}
        </span>
      </div>
    </div>
  )
}
