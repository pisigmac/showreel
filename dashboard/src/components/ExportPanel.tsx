import { useState, useEffect, useCallback } from 'react'
import './ExportPanel.css'

interface ExportPanelProps {
  timeline: any
  captureId: string
}

interface ExportJob {
  id: string
  format: string
  profile: string
  status: 'idle' | 'started' | 'processing' | 'complete' | 'error'
  progress: number
  path?: string
  error?: string
  cloudUrl?: string
}

interface WatermarkConfig {
  text: string
  fontSize: number
  color: string
  position: string
  opacity: number
  background: string
  enabled: boolean
}

export default function ExportPanel({ timeline, captureId }: ExportPanelProps) {
  const [selectedFormat, setSelectedFormat] = useState('mp4')
  const [selectedProfile, setSelectedProfile] = useState('fullhd')
  const [jobs, setJobs] = useState<ExportJob[]>([])
  const [exporting, setExporting] = useState(false)
  const [showWatermark, setShowWatermark] = useState(false)
  const [watermark, setWatermark] = useState<WatermarkConfig>({
    text: 'Showreel',
    fontSize: 24,
    color: '#FFFFFF',
    position: 'bottom-right',
    opacity: 0.7,
    background: 'rgba(0,0,0,0.5)',
    enabled: false,
  })
  const [cloudUpload, setCloudUpload] = useState(false)

  // Connect to SSE for progress updates
  useEffect(() => {
    const evtSource = new EventSource('/api/v1/export/progress')

    evtSource.onmessage = (event) => {
      try {
        const data = JSON.parse(event.data)
        setJobs(prev => {
          const existing = prev.find(j => j.id === data.id)
          if (existing) {
            return prev.map(j => j.id === data.id 
              ? { ...j, status: data.status, progress: data.progress || j.progress, path: data.path, error: data.error, cloudUrl: data.cloudUrl }
              : j
            )
          }
          return prev
        })
      } catch (e) {
        // Ignore parse errors
      }
    }

    evtSource.onerror = () => {
      // Auto-reconnects
    }

    return () => evtSource.close()
  }, [])

  const handleExport = useCallback(async () => {
    if (!captureId || exporting) return
    setExporting(true)

    const jobId = `job_${Date.now()}`
    setJobs(prev => [...prev, {
      id: jobId,
      format: selectedFormat,
      profile: selectedProfile,
      status: 'started',
      progress: 0,
    }])

    try {
      const res = await fetch(`/api/v1/captures/${captureId}/export`, {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({
          format: selectedFormat,
          profile: selectedProfile,
          watermark: watermark.enabled ? watermark : undefined,
          cloud_upload: cloudUpload,
        })
      })

      if (!res.ok) throw new Error(`HTTP ${res.status}`)
      const data = await res.json()

      setJobs(prev => prev.map(j => 
        j.id === jobId ? { ...j, id: data.export_id, status: 'processing' } : j
      ))
    } catch (err: any) {
      setJobs(prev => prev.map(j => 
        j.id === jobId ? { ...j, status: 'error', error: err.message } : j
      ))
    } finally {
      setExporting(false)
    }
  }, [captureId, selectedFormat, selectedProfile, watermark, cloudUpload, exporting])

  const handleBatchExport = useCallback(async () => {
    const profiles = ['twitter', 'github', 'producthunt', 'fullhd']
    const formats = ['mp4', 'gif', 'mp4', 'mp4']

    for (let i = 0; i < profiles.length; i++) {
      setSelectedFormat(formats[i])
      setSelectedProfile(profiles[i])
      await handleExport()
      await new Promise(r => setTimeout(r, 500))
    }
  }, [handleExport])

  const formatDuration = (ms?: number) => {
    if (!ms) return '0:00'
    const s = Math.floor(ms / 1000)
    const m = Math.floor(s / 60)
    return `${m}:${(s % 60).toString().padStart(2, '0')}`
  }

  const profiles = [
    { value: 'twitter', label: 'Twitter', desc: '1200×675, 30s max', format: 'mp4' },
    { value: 'github', label: 'GitHub', desc: '800×400, GIF, 30s max', format: 'gif' },
    { value: 'producthunt', label: 'Product Hunt', desc: '1920×1080, 60s', format: 'mp4' },
    { value: 'fullhd', label: 'Full HD', desc: '1920×1080, 60fps', format: 'mp4' },
  ]

  return (
    <div className="export-panel">
      <h3 className="export-title">Export</h3>

      <div className="export-section">
        <label className="export-label">Format</label>
        <div className="export-options">
          {['mp4', 'gif', 'webm'].map(fmt => (
            <button 
              key={fmt}
              className={`export-option ${selectedFormat === fmt ? 'active' : ''}`}
              onClick={() => setSelectedFormat(fmt)}
            >
              {fmt.toUpperCase()}
            </button>
          ))}
        </div>
      </div>

      <div className="export-section">
        <label className="export-label">Profile</label>
        <div className="export-profiles">
          {profiles.map(p => (
            <button
              key={p.value}
              className={`export-profile ${selectedProfile === p.value ? 'active' : ''}`}
              onClick={() => {
                setSelectedProfile(p.value)
                setSelectedFormat(p.format)
              }}
            >
              <span className="export-profile-name">{p.label}</span>
              <span className="export-profile-desc">{p.desc}</span>
            </button>
          ))}
        </div>
      </div>

      <div className="export-section">
        <label className="export-label">Effects</label>
        <div className="export-checks">
          <label className="export-check">
            <input type="checkbox" defaultChecked />
            <span>Auto-zoom on key moments</span>
          </label>
          <label className="export-check">
            <input type="checkbox" defaultChecked />
            <span>Smooth cursor path</span>
          </label>
          <label className="export-check">
            <input type="checkbox" />
            <span>Caption overlays</span>
          </label>
          <label className="export-check">
            <input type="checkbox" />
            <span>Mouse click visualization</span>
          </label>
        </div>
      </div>

      <div className="export-section">
        <label className="export-label" onClick={() => setShowWatermark(!showWatermark)} style={{ cursor: 'pointer' }}>
          Watermark {showWatermark ? '▼' : '▶'}
        </label>
        {showWatermark && (
          <div className="watermark-config">
            <label className="export-check">
              <input 
                type="checkbox" 
                checked={watermark.enabled}
                onChange={e => setWatermark({ ...watermark, enabled: e.target.checked })}
              />
              <span>Enable watermark</span>
            </label>
            <div className="form-group">
              <label className="form-label">Text</label>
              <input
                type="text"
                value={watermark.text}
                onChange={e => setWatermark({ ...watermark, text: e.target.value })}
                className="form-input"
                disabled={!watermark.enabled}
              />
            </div>
            <div className="form-group">
              <label className="form-label">Position</label>
              <select
                value={watermark.position}
                onChange={e => setWatermark({ ...watermark, position: e.target.value })}
                className="form-select"
                disabled={!watermark.enabled}
              >
                <option value="top-left">Top Left</option>
                <option value="top-right">Top Right</option>
                <option value="bottom-left">Bottom Left</option>
                <option value="bottom-right">Bottom Right</option>
                <option value="center">Center</option>
              </select>
            </div>
            <div className="form-group">
              <label className="form-label">Opacity: {watermark.opacity}</label>
              <input
                type="range"
                min="0.1"
                max="1"
                step="0.1"
                value={watermark.opacity}
                onChange={e => setWatermark({ ...watermark, opacity: parseFloat(e.target.value) })}
                disabled={!watermark.enabled}
              />
            </div>
          </div>
        )}
      </div>

      <div className="export-section">
        <label className="export-check">
          <input 
            type="checkbox" 
            checked={cloudUpload}
            onChange={e => setCloudUpload(e.target.checked)}
          />
          <span>Upload to cloud storage (S3)</span>
        </label>
      </div>

      <div className="export-info">
        <div className="export-stat">
          <span className="export-stat-label">Duration</span>
          <span className="export-stat-value">{formatDuration(timeline.duration_ms)}</span>
        </div>
        <div className="export-stat">
          <span className="export-stat-label">Events</span>
          <span className="export-stat-value">{timeline.events?.length || 0}</span>
        </div>
        <div className="export-stat">
          <span className="export-stat-label">Captions</span>
          <span className="export-stat-value">{timeline.captions?.length || 0}</span>
        </div>
        <div className="export-stat">
          <span className="export-stat-label">Effects</span>
          <span className="export-stat-value">{timeline.effects?.length || 0}</span>
        </div>
      </div>

      <button 
        className="btn btn-primary export-btn" 
        onClick={handleExport}
        disabled={exporting}
      >
        {exporting ? 'Starting...' : 'Render & Download'}
      </button>

      <button 
        className="btn btn-secondary export-btn" 
        onClick={handleBatchExport}
        disabled={exporting}
        style={{ marginTop: 8 }}
      >
        Batch Export (All Profiles)
      </button>

      {jobs.length > 0 && (
        <div className="export-jobs">
          <h4 className="export-jobs-title">Export Jobs</h4>
          {jobs.map(job => (
            <div key={job.id} className={`export-job ${job.status}`}>
              <div className="export-job-header">
                <span className="export-job-name">{job.profile} ({job.format})</span>
                <span className={`export-job-status ${job.status}`}>
                  {job.status === 'complete' ? '✓' : job.status === 'error' ? '✗' : '⟳'}
                </span>
              </div>
              {job.status !== 'complete' && job.status !== 'error' && (
                <div className="export-job-progress">
                  <div className="export-job-progress-bar" style={{ width: `${job.progress}%` }} />
                </div>
              )}
              {job.error && <div className="export-job-error">{job.error}</div>}
              {job.cloudUrl && (
                <div className="export-job-cloud">
                  <a href={job.cloudUrl} target="_blank" rel="noopener noreferrer" className="export-download-link">
                    Cloud URL
                  </a>
                </div>
              )}
              {job.path && !job.cloudUrl && (
                <div className="export-job-path">
                  <a href={`/api/v1/export/${job.id}/download`} className="export-download-link">
                    Download
                  </a>
                </div>
              )}
            </div>
          ))}
        </div>
      )}
    </div>
  )
}
