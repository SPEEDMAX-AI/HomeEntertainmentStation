import { AudioLines, ChevronRight, Play } from 'lucide-react';

export function BrandMark({ brand }) {
  if (brand === 'netflix') return <span className="brand-letter brand-netflix">N</span>;
  if (brand === 'youtube') return <span className="brand-youtube"><Play aria-hidden="true" fill="currentColor" strokeWidth={0} /></span>;
  if (brand === 'prime') return <span className="brand-prime">a<span>⌣</span></span>;
  if (brand === 'plex') return <span className="brand-plex"><ChevronRight aria-hidden="true" strokeWidth={2.4} strokeDasharray="0.1 2.2" /></span>;
  if (brand === 'disney') return <span className="brand-disney">D<span>+</span></span>;
  if (brand === 'spotify') return <span className="brand-spotify"><AudioLines aria-hidden="true" strokeWidth={2.4} strokeDasharray="0.1 2.2" /></span>;
  return null;
}

export function SectionHeading({ title, meta }) {
  return (
    <div className="section-heading">
      <h2>{title}</h2>
      {meta && <span>{meta}</span>}
    </div>
  );
}

export function AppTile({ item, activeId, onActivate, onOpen }) {
  const active = activeId === item.id;
  return (
    <button
      className={`app-tile nav-item ${active ? 'is-active' : ''}`}
      style={{ '--brand': item.color }}
      data-nav={item.id}
      tabIndex={active ? 0 : -1}
      aria-label={`Open ${item.name}`}
      onClick={() => { onActivate(item.id); onOpen(item); }}
    >
      <span className="app-tile-glow" />
      <span className="favorite-icon"><BrandMark brand={item.brand} /></span>
      <span className="favorite-name">{item.name}</span>
      <span className="focus-indicator" aria-hidden="true" />
    </button>
  );
}

export function MediaCard({ item, activeId, onActivate, onOpen }) {
  const active = activeId === item.id;
  return (
    <button
      className={`media-card nav-item ${active ? 'is-active' : ''}`}
      data-nav={item.id}
      tabIndex={active ? 0 : -1}
      aria-label={`Continue ${item.name}, ${item.episode}`}
      onClick={() => { onActivate(item.id); onOpen(item); }}
    >
      <span className="media-art">
        <img src={item.image} alt="" draggable="false" />
        <span className="media-shade" />
        <span className="source-badge"><span style={{ background: item.color }} />{item.source}</span>
        <span className="media-play"><Play fill="currentColor" strokeWidth={0} /></span>
        <span className="media-overlay-title">{item.name}</span>
        <span className="progress-track" aria-hidden="true"><span style={{ width: `${item.progress}%` }} /></span>
      </span>
    </button>
  );
}

export function InputCard({ item, activeId, onActivate, onOpen }) {
  const Icon = item.icon;
  const active = activeId === item.id;
  return (
    <button
      className={`input-card nav-item ${active ? 'is-active' : ''}`}
      data-nav={item.id}
      tabIndex={active ? 0 : -1}
      aria-label={`Switch to ${item.name}, ${item.source}`}
      onClick={() => { onActivate(item.id); onOpen(item); }}
    >
      <img src={item.image} alt="" draggable="false" />
      <span className="input-shade" />
      <span className="input-topline"><span>{item.name}</span><span className="input-status"><span />{item.status}</span></span>
      <span className="input-source"><Icon size={14} strokeWidth={1.8} />{item.source}</span>
    </button>
  );
}

export function DrawerApp({ item, index, activeId, onActivate, onOpen }) {
  const Icon = item.icon;
  const active = activeId === item.id;
  return (
    <button
      className={`drawer-app nav-item ${active ? 'is-active' : ''}`}
      style={{ '--brand': item.color, '--index': index }}
      data-nav={item.id}
      tabIndex={active ? 0 : -1}
      aria-label={`Open ${item.name}`}
      onClick={() => { onActivate(item.id); onOpen(item); }}
    >
      <span className="drawer-app-icon">{item.brand ? <BrandMark brand={item.brand} /> : <Icon aria-hidden="true" strokeWidth={2} strokeDasharray="0.1 2.3" />}</span>
      <span className="drawer-app-name">{item.name}</span>
      <span className="focus-indicator" aria-hidden="true" />
    </button>
  );
}
