import { Link, useLocation } from 'react-router-dom'
import './Navigation.css'

export default function Navigation() {
  const location = useLocation()

  const navItems = [
    { path: '/', label: 'Captures', icon: '🎬' },
    { path: '/settings', label: 'Settings', icon: '⚙️' },
  ]

  return (
    <nav className="navigation">
      <div className="nav-brand">
        <div className="nav-logo">▶</div>
        <span className="nav-title">Showreel</span>
      </div>

      <div className="nav-links">
        {navItems.map(item => (
          <Link
            key={item.path}
            to={item.path}
            className={`nav-link ${location.pathname === item.path ? 'active' : ''}`}
          >
            <span className="nav-icon">{item.icon}</span>
            <span>{item.label}</span>
          </Link>
        ))}
      </div>

      <div className="nav-footer">
        <span className="nav-version">v0.1.0</span>
      </div>
    </nav>
  )
}
