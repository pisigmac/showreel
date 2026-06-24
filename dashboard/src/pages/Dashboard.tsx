import { useState, useEffect, useCallback } from 'react'
import { Link } from 'react-router-dom'
import './Dashboard.css'

interface Capture {
  id: string
  path: string
  type?: string
  created_at?: number
  duration_ms?: number
}

export default function Dashboard() {
  const [captures, setCaptures] = useState<Capture[]>([])
  const [loading, setLoading] = useState(true)
  const [error, setError] = useState<string | null>(null)

  const fetchCaptures = useCallback(() => {
    fetch('/api/v1/captures')
      .then(r => {
        if (!r.ok) throw new Error(`HTTP ${r.status}`)
        return r.json()
      })
      .then(data => {
        setCaptures(data.captures || [])
        setLoading(false)
        setError(null)
      })
      .catch(err => {
        setError(err.message)
        setLoading(false)
      })
  }, [])

  useEffect(() => {
    fetchCaptures()
    const interval = setInterval(fetchCaptures, 5000)
    return () => clearInterval(interval)
  }, [fetchCaptures])

  const handleNewCapture = () => {
    alert('Use the CLI to capture:

showreel capture https://example.com --mode browser
showreel capture --mode terminal')
  }

  const formatDuration = (ms?: number) => {
    if (!ms) return '0:00'
    const s = Math.floor(ms / 1000)
    const m = Math.floor(s / 60)
    return `${m}:${(s % 60).toString().padStart(2, '0')}`
  }

  return (
    <div className="dashboard">
      <header className="dashboard-header">
        <div>
          <h1>Your Captures</h1>
          <p className="dashboard-subtitle">
            {captures.length} recording{captures.length !== 1 ? 's' : ''} ready for editing
          </p>
        </div>
        <div className="dashboard-actions">
          <button className="btn btn-primary" onClick={handleNewCapture}>
            + New Capture
          </button>
        </div>
      </header>

      {error && (
        <div className="error-banner">
          <span>⚠️ API Error: {error}</span>
          <button onClick={fetchCaptures} className="btn btn-sm">Retry</button>
        </div>
      )}

      {loading ? (
        <div className="loading-state">
          <div className="spinner" />
          <span>Loading captures...</span>
        </div>
      ) : captures.length === 0 ? (
        <div className="empty-state">
          <div className="empty-icon">🎬</div>
          <h3>No captures yet</h3>
          <p>Start recording from the CLI:</p>
          <code className="code-block">
            showreel capture https://example.com --mode browser
          </code>
          <code className="code-block">
            showreel capture --mode terminal
          </code>
          <p className="empty-hint">
            Make sure the dashboard server is running with <code>showreel dashboard</code>
          </p>
        </div>
      ) : (
        <div className="captures-grid">
          {captures.map(capture => (
            <Link
              key={capture.id}
              to={`/editor/${capture.id}`}
              className="capture-card"
            >
              <div className="capture-thumbnail">
                <div className="capture-type-badge">
                  {capture.type === 'browser' ? '🌐' : '💻'}
                </div>
                <div className="capture-duration">
                  {formatDuration(capture.duration_ms)}
                </div>
              </div>
              <div className="capture-info">
                <h4 className="capture-name" title={capture.id}>{capture.id}</h4>
                <div className="capture-meta-row">
                  <span className="capture-meta">{capture.type || 'unknown'}</span>
                  <span className="capture-date">
                    {capture.created_at 
                      ? new Date(capture.created_at).toLocaleDateString() 
                      : 'Unknown date'}
                  </span>
                </div>
              </div>
            </Link>
          ))}
        </div>
      )}
    </div>
  )
}
