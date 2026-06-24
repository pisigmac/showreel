import { useState, useEffect, useCallback, useRef } from 'react'
import { useParams } from 'react-router-dom'
import Timeline from '../components/Timeline'
import Preview from '../components/Preview'
import ExportPanel from '../components/ExportPanel'
import './Editor.css'

interface TimelineData {
  tracks: any[]
  events: any[]
  captions: any[]
  effects: any[]
  duration_ms: number
  source_type: string
}

export default function Editor() {
  const { id } = useParams()
  const [timeline, setTimeline] = useState<TimelineData | null>(null)
  const [loading, setLoading] = useState(true)
  const [error, setError] = useState<string | null>(null)
  const [currentTime, setCurrentTime] = useState(0)
  const [isPlaying, setIsPlaying] = useState(false)
  const [processing, setProcessing] = useState(false)
  const playIntervalRef = useRef<ReturnType<typeof setInterval> | null>(null)

  useEffect(() => {
    if (!id) return
    fetch(`/api/v1/captures/${id}/timeline`)
      .then(r => {
        if (!r.ok) throw new Error(`HTTP ${r.status}`)
        return r.json()
      })
      .then(data => {
        setTimeline(data)
        setLoading(false)
      })
      .catch(err => {
        setError(err.message)
        setLoading(false)
      })
  }, [id])

  // Keyboard shortcuts
  useEffect(() => {
    const handleKeyDown = (e: KeyboardEvent) => {
      if (e.target instanceof HTMLInputElement || e.target instanceof HTMLTextAreaElement) return

      switch (e.key.toLowerCase()) {
        case ' ':
          e.preventDefault()
          togglePlay()
          break
        case 'j':
          e.preventDefault()
          seekRelative(-5000)
          break
        case 'k':
          e.preventDefault()
          setIsPlaying(false)
          break
        case 'l':
          e.preventDefault()
          seekRelative(5000)
          break
        case 'arrowleft':
          e.preventDefault()
          seekRelative(-1000)
          break
        case 'arrowright':
          e.preventDefault()
          seekRelative(1000)
          break
        case 'home':
          e.preventDefault()
          setCurrentTime(0)
          break
        case 'end':
          e.preventDefault()
          if (timeline) setCurrentTime(timeline.duration_ms)
          break
      }
    }

    window.addEventListener('keydown', handleKeyDown)
    return () => window.removeEventListener('keydown', handleKeyDown)
  }, [isPlaying, timeline])

  const togglePlay = useCallback(() => {
    setIsPlaying(prev => !prev)
  }, [])

  const seekRelative = useCallback((delta: number) => {
    setCurrentTime(prev => {
      const next = Math.max(0, prev + delta)
      return timeline ? Math.min(next, timeline.duration_ms) : next
    })
  }, [timeline])

  useEffect(() => {
    if (isPlaying && timeline) {
      playIntervalRef.current = setInterval(() => {
        setCurrentTime(prev => {
          const next = prev + 100
          if (next >= timeline.duration_ms) {
            setIsPlaying(false)
            return timeline.duration_ms
          }
          return next
        })
      }, 100)
    } else {
      if (playIntervalRef.current) {
        clearInterval(playIntervalRef.current)
        playIntervalRef.current = null
      }
    }
    return () => {
      if (playIntervalRef.current) clearInterval(playIntervalRef.current)
    }
  }, [isPlaying, timeline])

  const handleProcess = async (options: { captions?: boolean; detectScenes?: boolean }) => {
    if (!id || processing) return
    setProcessing(true)
    try {
      const res = await fetch(`/api/v1/captures/${id}/process`, {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify(options)
      })
      if (!res.ok) throw new Error(`HTTP ${res.status}`)
      const data = await res.json()
      alert(`Processed: ${data.captions} captions, ${data.effects} effects added`)
      // Reload timeline
      const tlRes = await fetch(`/api/v1/captures/${id}/timeline`)
      const tlData = await tlRes.json()
      setTimeline(tlData)
    } catch (err: any) {
      alert(`Process failed: ${err.message}`)
    } finally {
      setProcessing(false)
    }
  }

  if (loading) return <div className="editor-loading">Loading editor...</div>
  if (error) return <div className="editor-error">Error: {error}</div>
  if (!timeline) return <div className="editor-error">Failed to load timeline</div>

  return (
    <div className="editor">
      <header className="editor-header">
        <h2 title={id}>{id?.slice(0, 40)}{id && id.length > 40 ? '...' : ''}</h2>
        <div className="editor-actions">
          <button 
            className="btn btn-secondary" 
            onClick={() => handleProcess({ captions: true })}
            disabled={processing}
          >
            {processing ? 'Processing...' : 'Auto-Captions'}
          </button>
          <button 
            className="btn btn-secondary"
            onClick={() => handleProcess({ detectScenes: true })}
            disabled={processing}
          >
            Detect Scenes
          </button>
        </div>
      </header>

      <div className="editor-workspace">
        <div className="editor-preview-area">
          <Preview 
            timeline={timeline} 
            currentTime={currentTime}
            isPlaying={isPlaying}
            onTogglePlay={togglePlay}
          />
        </div>

        <div className="editor-side-panel">
          <ExportPanel timeline={timeline} captureId={id || ''} />
        </div>
      </div>

      <div className="editor-timeline-area">
        <Timeline 
          timeline={timeline} 
          currentTime={currentTime}
          onSeek={setCurrentTime}
          isPlaying={isPlaying}
        />
      </div>

      <div className="keyboard-hints">
        <kbd>Space</kbd> Play/Pause
        <kbd>J</kbd> -5s
        <kbd>K</kbd> Pause
        <kbd>L</kbd> +5s
        <kbd>←</kbd> -1s
        <kbd>→</kbd> +1s
      </div>
    </div>
  )
}
