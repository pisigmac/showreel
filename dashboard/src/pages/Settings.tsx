import { useState } from 'react'
import './Settings.css'

interface ConfigForm {
  ai_enabled: boolean
  ai_provider: string
  ai_api_key: string
  ai_model: string
  ffmpeg_path: string
  default_profile: string
}

export default function Settings() {
  const [config, setConfig] = useState<ConfigForm>({
    ai_enabled: true,
    ai_provider: 'openai',
    ai_api_key: '',
    ai_model: 'gpt-4o-mini',
    ffmpeg_path: '',
    default_profile: 'fullhd',
  })

  const handleChange = (field: keyof ConfigForm, value: string | boolean) => {
    setConfig(prev => ({ ...prev, [field]: value }))
  }

  return (
    <div className="settings">
      <header className="settings-header">
        <h1>Settings</h1>
        <p className="settings-subtitle">Configure capture, AI, and export preferences</p>
      </header>

      <div className="settings-sections">
        <section className="settings-section">
          <h3>AI Services</h3>
          <div className="form-group">
            <label className="form-label">Enable AI</label>
            <input
              type="checkbox"
              checked={config.ai_enabled}
              onChange={e => handleChange('ai_enabled', e.target.checked)}
              className="form-checkbox"
            />
          </div>

          <div className="form-group">
            <label className="form-label">Provider</label>
            <select
              value={config.ai_provider}
              onChange={e => handleChange('ai_provider', e.target.value)}
              className="form-select"
            >
              <option value="openai">OpenAI</option>
              <option value="anthropic">Anthropic</option>
              <option value="local">Local LLM</option>
            </select>
          </div>

          <div className="form-group">
            <label className="form-label">API Key</label>
            <input
              type="password"
              value={config.ai_api_key}
              onChange={e => handleChange('ai_api_key', e.target.value)}
              placeholder="sk-..."
              className="form-input"
            />
          </div>

          <div className="form-group">
            <label className="form-label">Model</label>
            <input
              type="text"
              value={config.ai_model}
              onChange={e => handleChange('ai_model', e.target.value)}
              className="form-input"
            />
          </div>
        </section>

        <section className="settings-section">
          <h3>Export</h3>
          <div className="form-group">
            <label className="form-label">FFmpeg Path</label>
            <input
              type="text"
              value={config.ffmpeg_path}
              onChange={e => handleChange('ffmpeg_path', e.target.value)}
              placeholder="/usr/bin/ffmpeg (auto-detected if empty)"
              className="form-input"
            />
          </div>

          <div className="form-group">
            <label className="form-label">Default Profile</label>
            <select
              value={config.default_profile}
              onChange={e => handleChange('default_profile', e.target.value)}
              className="form-select"
            >
              <option value="twitter">Twitter (1200×675)</option>
              <option value="github">GitHub (800×400 GIF)</option>
              <option value="producthunt">Product Hunt (1920×1080)</option>
              <option value="fullhd">Full HD (1920×1080 60fps)</option>
            </select>
          </div>
        </section>
      </div>

      <div className="settings-footer">
        <button className="btn btn-primary">Save Configuration</button>
      </div>
    </div>
  )
}
