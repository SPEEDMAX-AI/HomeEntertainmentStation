import { useCallback, useEffect, useRef, useState } from 'react';
import {
  AppWindow,
  AudioLines,
  Cable,
  CalendarDays,
  ChevronRight,
  CircleHelp,
  Clock3,
  Clapperboard,
  CloudSun,
  Compass,
  Download,
  Gamepad2,
  Grid2X2,
  Image as ImageIcon,
  LayoutGrid,
  Library,
   Moon,
  Music2,
  Play,
  Search,
  Settings,
  ShoppingBag,
  SlidersHorizontal,
  Sparkles,
  TrendingUp,
  Tv,
  Wifi,
  X,
} from 'lucide-react';

const favorites = [
  { id: 'netflix', name: 'Netflix', brand: 'netflix', color: '#e50914' },
  { id: 'youtube', name: 'YouTube', brand: 'youtube', color: '#ff0033' },
  { id: 'prime', name: 'Prime Video', brand: 'prime', color: '#00a8e1' },
  { id: 'plex', name: 'Plex', brand: 'plex', color: '#e5a00d' },
  { id: 'disney', name: 'Disney+', brand: 'disney', color: '#72a5ff' },
  { id: 'spotify', name: 'Spotify', brand: 'spotify', color: '#1ed760' },
];

const continueWatching = [
  {
    id: 'dune',
    name: 'Dune: Part Two',
    image: '/artwork/dune-part-two.jpg',
    source: 'Max',
    episode: '2h 1m left',
    detail: '2024 · Sci-Fi',
    progress: 32,
    color: '#e5a00d',
  },
  {
    id: 'last-of-us',
    name: 'The Last of Us',
    image: '/artwork/the-last-of-us.jpg',
    source: 'Max',
    episode: 'S1 E6 · 18m left',
    detail: 'Kin',
    progress: 68,
    color: '#9db7a0',
  },
  {
    id: 'batman',
    name: 'The Batman',
    image: '/artwork/the-batman.jpg',
    source: 'Max',
    episode: '1h 12m left',
    detail: '2022 · Crime',
    progress: 61,
    color: '#e47442',
  },
  {
    id: 'interstellar',
    name: 'Interstellar',
    image: '/artwork/interstellar.jpg',
    source: 'Prime Video',
    episode: '48m left',
    detail: '2014 · Sci-Fi',
    progress: 74,
    color: '#c5d9e8',
  },
];

const inputs = [
  {
    id: 'hdmi1',
    name: 'HDMI 1',
    source: 'PlayStation 5',
    image: '/artwork/hdmi-gaming.jpg',
    status: 'Playing',
    icon: Gamepad2,
  },
  {
    id: 'hdmi2',
    name: 'HDMI 2',
    source: 'Live TV',
    image: '/artwork/hdmi-sports.jpg',
    status: 'Live',
    icon: Tv,
  },
];

const allApps = [
  { id: 'apple-tv', name: 'Apple TV', icon: Tv, color: '#e8e8e8' },
  { id: 'vlc', name: 'VLC', icon: Clapperboard, color: '#ff8a38' },
  { id: 'jellyfin', name: 'Jellyfin', icon: Library, color: '#9c8cff' },
  { id: 'steam-link', name: 'Steam Link', icon: Gamepad2, color: '#66c0f4' },
  { id: 'moonlight', name: 'Moonlight', icon: Moon, color: '#d9ff6c' },
  { id: 'browser', name: 'Browser', icon: Compass, color: '#73a7ff' },
  { id: 'app-manager', name: 'App manager', icon: AppWindow, color: '#a1a9ad' },
  { id: 'preferences', name: 'Preferences', icon: SlidersHorizontal, color: '#a1a9ad' },
];

const moreApps = [
  { id: 'play-store', name: 'Play Store', icon: ShoppingBag, color: '#75c99b' },
  { id: 'youtube-music', name: 'YouTube Music', icon: Music2, color: '#ff615c' },
  { id: 'inputs', name: 'TV inputs', icon: Cable, color: '#9aa8ff' },
  { id: 'downloads', name: 'Downloads', icon: Download, color: '#82b5dc' },
  { id: 'help', name: 'Help & feedback', icon: CircleHelp, color: '#a1a9ad' },
];

const wallpapers = [
  { id: 'spectrum', name: 'Spectrum · 6 images', image: '/wallpapers/mixed-6.jpg' },
  { id: 'quintet', name: 'Quintet · 5 images', image: '/wallpapers/mixed-5.jpg' },
  { id: 'quartet', name: 'Quartet · 4 images', image: '/wallpapers/mixed-4.jpg' },
  { id: 'triad', name: 'Triad · 3 images', image: '/wallpapers/mixed-3.jpg' },
  { id: 'duo', name: 'Duo · 2 images', image: '/wallpapers/mixed-2.jpg' },
  { id: 'graphite', name: 'Blank · Wallpaper off', image: null },
];

const viewAllItem = { id: 'view-all', name: 'App library', icon: Grid2X2, color: '#c8102e' };
const nowPlayingItem = { id: 'now-playing', name: 'Nightcall' };
const navItems = [...favorites, ...inputs, ...continueWatching, viewAllItem];
const drawerApps = [...favorites, ...allApps, ...moreApps].map((item) => ({
  ...item,
  id: `drawer-${item.id}`,
}));

function BrandMark({ brand }) {
  if (brand === 'netflix') {
    return <span className="brand-letter brand-netflix">N</span>;
  }

  if (brand === 'youtube') {
    return (
      <span className="brand-youtube">
        <Play aria-hidden="true" fill="currentColor" strokeWidth={0} />
      </span>
    );
  }

  if (brand === 'prime') {
    return <span className="brand-prime">a<span>⌣</span></span>;
  }

  if (brand === 'plex') {
    return (
      <span className="brand-plex">
        <ChevronRight aria-hidden="true" strokeWidth={2.4} strokeDasharray="0.1 2.2" />
      </span>
    );
  }

  if (brand === 'disney') {
    return <span className="brand-disney">D<span>+</span></span>;
  }

  if (brand === 'spotify') {
    return (
      <span className="brand-spotify">
        <AudioLines aria-hidden="true" strokeWidth={2.4} strokeDasharray="0.1 2.2" />
      </span>
    );
  }

  return null;
}

function SectionHeading({ title, meta }) {
  return (
    <div className="section-heading">
      <h2>{title}</h2>
      {meta && <span>{meta}</span>}
    </div>
  );
}

function AppTile({ item, activeId, onActivate, onOpen }) {
  const active = activeId === item.id;

  return (
    <button
      className={`app-tile nav-item ${active ? 'is-active' : ''}`}
      style={{ '--brand': item.color }}
      data-nav={item.id}
      tabIndex={active ? 0 : -1}
      aria-label={`Open ${item.name}`}
      onClick={() => {
        onActivate(item.id);
        onOpen(item);
      }}
    >
      <span className="app-tile-glow" />
      <span className="favorite-icon"><BrandMark brand={item.brand} /></span>
      <span className="favorite-name">{item.name}</span>
      <span className="focus-indicator" aria-hidden="true" />
    </button>
  );
}

function MediaCard({ item, activeId, onActivate, onOpen }) {
  const active = activeId === item.id;

  return (
    <button
      className={`media-card nav-item ${active ? 'is-active' : ''}`}
      data-nav={item.id}
      tabIndex={active ? 0 : -1}
      aria-label={`Continue ${item.name}, ${item.episode}`}
      onClick={() => {
        onActivate(item.id);
        onOpen(item);
      }}
    >
      <span className="media-art">
        <img src={item.image} alt="" draggable="false" />
        <span className="media-shade" />
        <span className="source-badge"><span style={{ background: item.color }} />{item.source}</span>
        <span className="media-play"><Play fill="currentColor" strokeWidth={0} /></span>
        <span className="media-overlay-title">{item.name}</span>
        <span className="progress-track" aria-hidden="true">
          <span style={{ width: `${item.progress}%` }} />
        </span>
      </span>
    </button>
  );
}

function InputCard({ item, activeId, onActivate, onOpen }) {
  const Icon = item.icon;
  const active = activeId === item.id;

  return (
    <button
      className={`input-card nav-item ${active ? 'is-active' : ''}`}
      data-nav={item.id}
      tabIndex={active ? 0 : -1}
      aria-label={`Switch to ${item.name}, ${item.source}`}
      onClick={() => {
        onActivate(item.id);
        onOpen(item);
      }}
    >
      <img src={item.image} alt="" draggable="false" />
      <span className="input-shade" />
      <span className="input-topline">
        <span>{item.name}</span>
        <span className="input-status"><span />{item.status}</span>
      </span>
      <span className="input-source"><Icon size={14} strokeWidth={1.8} />{item.source}</span>
    </button>
  );
}

function MiniApp({ item, activeId, onActivate, onOpen }) {
  const Icon = item.icon;
  const active = activeId === item.id;
  const isViewAll = item.id === 'view-all';

  return (
    <button
      className={`mini-app nav-item ${isViewAll ? 'view-all-tile' : ''} ${active ? 'is-active' : ''}`}
      style={{ '--brand': item.color }}
      data-nav={item.id}
      tabIndex={active ? 0 : -1}
      aria-label={isViewAll ? 'View all apps' : `Open ${item.name}`}
      aria-haspopup={isViewAll ? 'dialog' : undefined}
      onClick={() => {
        onActivate(item.id);
        onOpen(item);
      }}
    >
      <span className="mini-icon"><Icon aria-hidden="true" strokeWidth={2} strokeDasharray="0.1 2.3" /></span>
      <span>{item.name}</span>
      <span className="focus-indicator" aria-hidden="true" />
    </button>
  );
}

function DrawerApp({ item, index, activeId, onActivate, onOpen }) {
  const Icon = item.icon;
  const active = activeId === item.id;

  return (
    <button
      className={`drawer-app nav-item ${active ? 'is-active' : ''}`}
      style={{ '--brand': item.color, '--index': index }}
      data-nav={item.id}
      tabIndex={active ? 0 : -1}
      aria-label={`Open ${item.name}`}
      onClick={() => {
        onActivate(item.id);
        onOpen(item);
      }}
    >
      <span className="drawer-app-icon">
        {item.brand ? <BrandMark brand={item.brand} /> : <Icon aria-hidden="true" strokeWidth={2} strokeDasharray="0.1 2.3" />}
      </span>
      <span className="drawer-app-name">{item.name}</span>
      <span className="focus-indicator" aria-hidden="true" />
    </button>
  );
}

function useClock() {
  const [now, setNow] = useState(new Date());

  useEffect(() => {
    const timer = window.setInterval(() => setNow(new Date()), 1000);
    return () => window.clearInterval(timer);
  }, []);

  return {
    now,
    time: new Intl.DateTimeFormat('en', { hour: '2-digit', minute: '2-digit', hour12: false }).format(now),
    seconds: String(now.getSeconds()).padStart(2, '0'),
    date: new Intl.DateTimeFormat('en', { weekday: 'short', month: 'short', day: 'numeric' }).format(now),
    weekday: new Intl.DateTimeFormat('en', { weekday: 'long' }).format(now),
    monthYear: new Intl.DateTimeFormat('en', { month: 'long', year: 'numeric' }).format(now),
  };
}

const widgetOptions = [
  { id: 'widget-weather', name: 'Weather', detail: 'London · 22° · Partly cloudy' },
  { id: 'widget-calendar', name: 'Date & calendar', detail: 'Today, weekday and month' },
  { id: 'widget-clock', name: 'Seconds clock', detail: 'Live digital seconds' },
  { id: 'widget-stocks', name: 'Stock market', detail: 'S&P 500 · NASDAQ · NIKKEI' },
  { id: 'widget-kanji', name: '汉字 Kanji', detail: 'Character, pinyin and meaning' },
  { id: 'widget-ai', name: 'Grok AI', detail: 'Ask anything prompt' },
  { id: 'widget-news', name: 'Hacker News', detail: 'Top technology stories' },
];

function App() {
  const [activeId, setActiveId] = useState('hdmi1');
  const [activeTab, setActiveTab] = useState('home');
  const [drawerOpen, setDrawerOpen] = useState(false);
  const [drawerClosing, setDrawerClosing] = useState(false);
  const [dockHovered, setDockHovered] = useState(false);
  const [dockFlying, setDockFlying] = useState(false);
   const [wallpaperIndex, setWallpaperIndex] = useState(0);
  const [wallpaperOpen, setWallpaperOpen] = useState(false);
  const [widgetOpen, setWidgetOpen] = useState(false);
  const [enabledWidgets, setEnabledWidgets] = useState([]);
  const [toast, setToast] = useState('');
  const widgetReturnFocus = useRef('hdmi1');
  const toastTimer = useRef(null);
  const drawerTimer = useRef(null);
  const downTimer = useRef(null);
  const wallpaperReturnFocus = useRef('dune');
  const { now, time, seconds, date, weekday, monthYear } = useClock();
  const dockExpanded = dockHovered || activeId === 'view-all' || favorites.some((item) => item.id === activeId);
  const wallpaper = wallpapers[wallpaperIndex];
  const calendarLeading = (new Date(now.getFullYear(), now.getMonth(), 1).getDay() + 6) % 7;
  const calendarDays = Array.from({ length: calendarLeading }, () => null).concat(
    Array.from({ length: new Date(now.getFullYear(), now.getMonth() + 1, 0).getDate() }, (_, index) => index + 1),
  );
  const widgetMessages = {
    'widget-weather': 'Weather · London · 22° · Partly cloudy',
    'widget-calendar': `${weekday}, ${monthYear} · ${now.getDate()}`,
    'widget-clock': `Seconds clock · ${time}:${seconds}`,
    'widget-stocks': 'Markets · S&P 500 +0.62% · NASDAQ +1.08%',
    'widget-kanji': '汉字 · hàn zì · Chinese character',
    'widget-ai': 'Grok is ready for your question',
    'widget-news': 'Hacker News · Top stories',
  };
  const activateWidget = (id) => showToast(widgetMessages[id] || 'Widget opened');

  const changeTab = (tab) => {
    setActiveTab(tab);
    const target = tab === 'home' ? 'hdmi1' : 'dune';
    setActiveId(target);
    window.setTimeout(() => focusItem(target), 0);
  };

  const openWallpaperSelector = () => {
    wallpaperReturnFocus.current = activeId;
    setActiveId(`wallpaper-${wallpaper.id}`);
    setWidgetOpen(false);
    setWallpaperOpen(true);
  };

  const openWidgetSelector = () => {
    widgetReturnFocus.current = activeId;
    setActiveId('widget-choice-widget-weather');
    setWallpaperOpen(false);
    setWidgetOpen(true);
  };

  const toggleWidget = (widgetId) => {
    const option = widgetOptions.find((item) => item.id === widgetId);
    setEnabledWidgets((current) => current.includes(widgetId) ? current.filter((id) => id !== widgetId) : [...current, widgetId]);
    showToast(option ? `${enabledWidgets.includes(widgetId) ? 'Removed' : 'Added'} · ${option.name}` : 'Widgets updated');
  };

  const focusItem = useCallback((id) => {
    const element = document.querySelector(`[data-nav="${id}"]`);
    if (!element) return;
    const reducedMotion = window.matchMedia('(prefers-reduced-motion: reduce)').matches;
    element.focus({ preventScroll: true });
    const scroller = element.closest('.media-grid, .widgets-collection-grid, .drawer-grid, .wallpaper-options');
    if (scroller) {
      const elementRect = element.getBoundingClientRect();
      const scrollerRect = scroller.getBoundingClientRect();
      if (scroller.classList.contains('media-grid') || scroller.classList.contains('widgets-collection-grid')) {
        scroller.scrollTo({
          left: scroller.scrollLeft + elementRect.left - scrollerRect.left - 8,
          behavior: reducedMotion ? 'auto' : 'smooth',
        });
      } else if (elementRect.top < scrollerRect.top || elementRect.bottom > scrollerRect.bottom) {
        scroller.scrollTo({
          top: scroller.scrollTop + elementRect.top - scrollerRect.top - 8,
          behavior: reducedMotion ? 'auto' : 'smooth',
        });
      }
    }
    setActiveId(id);
  }, []);

  const closeWallpaperSelector = useCallback(() => {
    const returnId = wallpaperReturnFocus.current;
    setWallpaperOpen(false);
    setWidgetOpen(false);
    setActiveId(returnId);
    window.setTimeout(() => focusItem(returnId), 0);
  }, [focusItem]);

  const closeWidgetSelector = useCallback(() => {
    const returnId = widgetReturnFocus.current;
    setWidgetOpen(false);
    setActiveId(returnId);
    window.setTimeout(() => focusItem(returnId), 0);
  }, [focusItem]);

  const showToast = useCallback((message) => {
    window.clearTimeout(toastTimer.current);
    setToast(message);
    toastTimer.current = window.setTimeout(() => setToast(''), 2200);
  }, []);

  const openItem = useCallback((item) => {
    if (item.id === 'view-all') {
      window.clearTimeout(drawerTimer.current);
      setDrawerClosing(false);
      setActiveId('drawer-netflix');
      setDrawerOpen(true);
      return;
    }
    if (inputs.some((input) => input.id === item.id)) {
      showToast(`Switching to ${item.name} · ${item.source}`);
      return;
    }
    if (item.id === 'now-playing') {
      showToast('Playing Nightcall · Kavinsky');
      return;
    }
    showToast(`${continueWatching.some((media) => media.id === item.id) ? 'Resuming' : 'Opening'} ${item.name}`);
  }, [showToast]);

  const closeDrawer = useCallback(() => {
    if (drawerClosing) return;
    setDrawerClosing(true);
    setActiveId('view-all');
    drawerTimer.current = window.setTimeout(() => {
      setDrawerOpen(false);
      setDrawerClosing(false);
      window.setTimeout(() => focusItem('view-all'), 0);
    }, 180);
  }, [drawerClosing, focusItem]);

  useEffect(() => {
    if (!drawerOpen || drawerClosing) return undefined;
    const frame = window.requestAnimationFrame(() => focusItem('drawer-netflix'));
    return () => window.cancelAnimationFrame(frame);
  }, [drawerClosing, drawerOpen, focusItem]);

  useEffect(() => {
    if (!wallpaperOpen) return undefined;
    const frame = window.requestAnimationFrame(() => focusItem(`wallpaper-${wallpaper.id}`));
    return () => window.cancelAnimationFrame(frame);
  }, [focusItem, wallpaper.id, wallpaperOpen]);

  useEffect(() => {
    if (!widgetOpen) return undefined;
    const frame = window.requestAnimationFrame(() => focusItem('widget-choice-widget-weather'));
    return () => window.cancelAnimationFrame(frame);
  }, [focusItem, widgetOpen]);

  useEffect(() => {
    const onKeyDown = (event) => {
      if (event.target.closest('.preview-chrome') || drawerClosing) return;
      const currentNavId = document.activeElement?.dataset.nav || activeId;

      if ((event.key === 'Escape' || event.key === 'Backspace') && widgetOpen) {
        event.preventDefault();
        closeWidgetSelector();
        return;
      }

      if (widgetOpen && (event.key === 'Enter' || event.key === ' ')) {
        const widgetId = currentNavId.replace('widget-choice-', '');
        if (widgetOptions.some((item) => item.id === widgetId)) {
          event.preventDefault();
          toggleWidget(widgetId);
        }
        return;
      }

      if ((event.key === 'Escape' || event.key === 'Backspace') && wallpaperOpen) {
        event.preventDefault();
        closeWallpaperSelector();
        return;
      }

      if (wallpaperOpen && (event.key === 'Enter' || event.key === ' ')) {
        const index = wallpapers.findIndex((item) => `wallpaper-${item.id}` === currentNavId);
        if (index >= 0) {
          event.preventDefault();
          setWallpaperIndex(index);
          showToast(`Wallpaper · ${wallpapers[index].name}`);
        }
        return;
      }

      if (event.key.toLowerCase() === 'g' && !drawerOpen && !wallpaperOpen && !widgetOpen) {
        event.preventDefault();
        openItem(viewAllItem);
        return;
      }

      if ((event.key === 'Escape' || event.key === 'Backspace') && drawerOpen) {
        event.preventDefault();
        closeDrawer();
        return;
      }

      if (event.key === 'Enter' || event.key === ' ') {
        if (drawerOpen && currentNavId === 'drawer-close') {
          event.preventDefault();
          closeDrawer();
          return;
        }
        if (!drawerOpen && !wallpaperOpen && !widgetOpen && currentNavId.startsWith('widget-') && enabledWidgets.includes(currentNavId)) {
          event.preventDefault();
          activateWidget(currentNavId);
          return;
        }
        const items = drawerOpen ? drawerApps : navItems;
        const item = items.find((entry) => entry.id === currentNavId);
        if (item) {
          event.preventDefault();
          openItem(item);
        }
        return;
      }

      if (!['ArrowLeft', 'ArrowRight', 'ArrowUp', 'ArrowDown'].includes(event.key)) return;
      event.preventDefault();

      const topIds = ['tab-home', 'tab-watching', 'system-search', 'system-widgets', 'system-wallpaper', 'system-settings'];
      const topIndex = topIds.indexOf(currentNavId);
      if (!drawerOpen && !wallpaperOpen && !widgetOpen && topIndex >= 0 && (event.key === 'ArrowLeft' || event.key === 'ArrowRight')) {
        const nextIndex = topIndex + (event.key === 'ArrowRight' ? 1 : -1);
        if (nextIndex >= 0 && nextIndex < topIds.length) {
          const nextId = topIds[nextIndex];
          if (nextId === 'tab-home') setActiveTab('home');
          if (nextId === 'tab-watching') setActiveTab('watching');
          focusItem(nextId);
        }
        return;
      }

      const contentIds = [...inputs, ...continueWatching].map((item) => item.id).concat(Object.keys(widgetMessages));
      if (!drawerOpen && !wallpaperOpen && !widgetOpen && contentIds.includes(currentNavId) && event.key === 'ArrowUp') {
        focusItem(activeTab === 'home' ? 'tab-home' : 'tab-watching');
        return;
      }

      const dockIds = [...favorites.map((item) => item.id), 'view-all'];
      const dockIndex = dockIds.indexOf(currentNavId);
      if (!drawerOpen && !wallpaperOpen && !widgetOpen && dockIndex >= 0 && (event.key === 'ArrowLeft' || event.key === 'ArrowRight')) {
        const nextIndex = dockIndex + (event.key === 'ArrowRight' ? 1 : -1);
        if (nextIndex >= 0 && nextIndex < dockIds.length) focusItem(dockIds[nextIndex]);
        return;
      }

      if (event.key === 'ArrowDown' && !event.repeat && !drawerOpen && !wallpaperOpen && !widgetOpen) {
        window.clearTimeout(downTimer.current);
        downTimer.current = window.setTimeout(() => {
          setDockFlying(true);
          setDrawerClosing(false);
          setActiveId('drawer-netflix');
          setDrawerOpen(true);
        }, 450);
      }

      const current = document.querySelector(`[data-nav="${currentNavId}"]`);
      if (!current) return;

      const currentRect = current.getBoundingClientRect();
      const origin = {
        x: currentRect.left + currentRect.width / 2,
        y: currentRect.top + currentRect.height / 2,
      };
      const direction = event.key.replace('Arrow', '').toLowerCase();
      const selector = drawerOpen
        ? '.app-drawer [data-nav]'
        : wallpaperOpen
          ? '.wallpaper-panel [data-nav]'
          : widgetOpen
            ? '.widget-panel [data-nav]'
            : '.launcher [data-nav]';
      const candidates = [...document.querySelectorAll(selector)]
        .filter((element) => element.dataset.nav !== currentNavId)
        .map((element) => {
          const rect = element.getBoundingClientRect();
          return {
            element,
            dx: rect.left + rect.width / 2 - origin.x,
            dy: rect.top + rect.height / 2 - origin.y,
          };
        })
        .filter(({ dx, dy }) => {
          if (direction === 'left') return dx < -8;
          if (direction === 'right') return dx > 8;
          if (direction === 'up') return dy < -8;
          return dy > 8;
        })
        .map((candidate) => {
          const horizontal = direction === 'left' || direction === 'right';
          const primary = horizontal ? Math.abs(candidate.dx) : Math.abs(candidate.dy);
          const crossAxis = horizontal ? Math.abs(candidate.dy) : Math.abs(candidate.dx);
          return { ...candidate, score: primary + crossAxis * (horizontal ? 3 : 1.35) };
        })
        .sort((a, b) => a.score - b.score);

      if (candidates[0]) focusItem(candidates[0].element.dataset.nav);
    };

    const onKeyUp = (event) => {
      if (event.key === 'ArrowDown') {
        window.clearTimeout(downTimer.current);
        setDockFlying(false);
      }
    };

    window.addEventListener('keydown', onKeyDown);
    window.addEventListener('keyup', onKeyUp);
    return () => {
      window.removeEventListener('keydown', onKeyDown);
      window.removeEventListener('keyup', onKeyUp);
    };
  }, [activeId, activeTab, closeDrawer, closeWallpaperSelector, closeWidgetSelector, drawerClosing, drawerOpen, enabledWidgets, focusItem, openItem, showToast, wallpaperOpen, widgetOpen]);

  useEffect(() => () => {
    window.clearTimeout(toastTimer.current);
    window.clearTimeout(drawerTimer.current);
  }, []);

  return (
    <div className="preview-stage is-fullscreen">
      <div className="tv-wrap">
        <div className="television">
          <div className="tv-screen">
            <div className={`launcher ${wallpaper.image ? 'has-wallpaper' : ''}`}>
              {wallpaper.image && (
                <div className="wallpaper" style={{ backgroundImage: `url(${wallpaper.image})` }} />
              )}
              <div className="wallpaper-scrim" />
              <div className="ambient ambient-one" />
              <div className="ambient ambient-two" />

              <header className="topbar content-shell" inert={drawerOpen || wallpaperOpen || widgetOpen}>
                <div className="brand-area">
                  <a className="wordmark" href="#" aria-label="Speed TV home" onClick={(event) => event.preventDefault()}>
                    <span className="nova-mark">S</span>
                    <span>Speed TV</span>
                  </a>
                  <span className="topbar-divider" />
                  <nav className="top-tabs" aria-label="Launcher sections">
                    <button type="button" className={`top-tab nav-item ${activeTab === 'home' ? 'is-tab-selected' : ''} ${activeId === 'tab-home' ? 'is-active' : ''}`} data-nav="tab-home" tabIndex={activeId === 'tab-home' ? 0 : -1} aria-current={activeTab === 'home' ? 'page' : undefined} onClick={() => changeTab('home')}>Home</button>
                    <button type="button" className={`top-tab nav-item ${activeTab === 'watching' ? 'is-tab-selected' : ''} ${activeId === 'tab-watching' ? 'is-active' : ''}`} data-nav="tab-watching" tabIndex={activeId === 'tab-watching' ? 0 : -1} aria-current={activeTab === 'watching' ? 'page' : undefined} onClick={() => changeTab('watching')}>Continue Watching</button>
                  </nav>
                </div>
                <div className="system-area">
                  <span className="system-time">{time}</span>
                  <button className={`system-button nav-item ${activeId === 'system-search' ? 'is-active' : ''}`} data-nav="system-search" tabIndex={activeId === 'system-search' ? 0 : -1} aria-label="Search apps" onClick={() => showToast('Search is not part of this visual preview')}>
                    <Search size={28} strokeWidth={2} strokeDasharray="0.1 2.4" />
                  </button>
                  <button className={`system-button nav-item ${activeId === 'system-widgets' ? 'is-active' : ''}`} data-nav="system-widgets" tabIndex={activeId === 'system-widgets' ? 0 : -1} aria-label="Add widgets" aria-expanded={widgetOpen} onClick={openWidgetSelector}>
                    <LayoutGrid size={28} strokeWidth={2} strokeDasharray="0.1 2.4" />
                  </button>
                  <button className={`system-button nav-item ${activeId === 'system-wallpaper' ? 'is-active' : ''}`} data-nav="system-wallpaper" tabIndex={activeId === 'system-wallpaper' ? 0 : -1} aria-label="Choose wallpaper" aria-expanded={wallpaperOpen} onClick={openWallpaperSelector}>
                    <ImageIcon size={28} strokeWidth={2} strokeDasharray="0.1 2.4" />
                  </button>
                  <Wifi className="wifi-icon" size={28} strokeWidth={2} strokeDasharray="0.1 2.4" aria-label="Wi-Fi connected" />
                  <button className={`system-button nav-item ${activeId === 'system-settings' ? 'is-active' : ''}`} data-nav="system-settings" tabIndex={activeId === 'system-settings' ? 0 : -1} aria-label="Launcher settings" onClick={() => showToast('Settings will live here')}>
                    <Settings size={28} strokeWidth={2} strokeDasharray="0.1 2.4" />
                  </button>
                </div>
              </header>

              <main className={`content home-content widget-board content-shell ${activeTab === 'watching' ? 'is-watching' : ''}`} inert={drawerOpen || wallpaperOpen || widgetOpen}>
                {activeTab === 'watching' && (
                  <section className="section widget continue-section" aria-labelledby="continue-title">
                    <div id="continue-title"><SectionHeading title="Continue watching" meta="04 items" /></div>
                    <div className="media-grid">
                      {continueWatching.map((item) => (
                        <MediaCard key={item.id} item={item} activeId={activeId} onActivate={setActiveId} onOpen={openItem} />
                      ))}
                    </div>
                  </section>
                )}

                {activeTab === 'home' && (
                  <section className="section widget inputs-section" aria-labelledby="inputs-title">
                    <div id="inputs-title"><SectionHeading title="Inputs" meta="02 sources" /></div>
                    <div className="inputs-grid">
                      {inputs.map((item) => (
                        <InputCard key={item.id} item={item} activeId={activeId} onActivate={setActiveId} onOpen={openItem} />
                      ))}
                    </div>
                  </section>
                )}

                <button
                  className={`section widget now-playing-widget nav-item ${activeId === 'now-playing' ? 'is-active' : ''}`}
                  data-nav="now-playing"
                  tabIndex={activeId === 'now-playing' ? 0 : -1}
                  onClick={() => {
                    setActiveId('now-playing');
                    openItem(nowPlayingItem);
                  }}
                >
                  <span className="now-playing-top"><span>Now playing</span><span>Spotify Connect</span></span>
                  <span className="now-playing-main">
                    <span className="album-mark"><Music2 size={47} strokeWidth={1.8} strokeDasharray="0.1 2.5" /></span>
                    <span className="track-copy"><strong>Nightcall</strong><span>Kavinsky</span><small>Drive · Original soundtrack</small></span>
                  </span>
                  <span className="track-progress"><span /><small>1:48</small><small>4:18</small></span>
                </button>

                {activeTab === 'home' && enabledWidgets.length > 0 && (
                  <section className="widgets-collection" aria-labelledby="widgets-title">
                    <div id="widgets-title"><SectionHeading title="Widgets" meta={`${String(enabledWidgets.length).padStart(2, '0')} active`} /></div>
                    <div className="widgets-collection-grid">
                    <button type="button" className={`section widget widget-card today-widget nav-item ${activeId === 'widget-weather' ? 'is-active' : ''}`} data-nav="widget-weather" hidden={!enabledWidgets.includes('widget-weather')} tabIndex={activeId === 'widget-weather' ? 0 : -1} aria-label="Weather in London" onClick={() => { setActiveId('widget-weather'); activateWidget('widget-weather'); }}>
                      <span className="weather-kicker">Weather · London · {date}</span>
                      <div className="weather-main">
                        <CloudSun className="weather-main-icon" size={64} strokeWidth={1.8} strokeDasharray="0.1 2.2" />
                        <span className="weather-temperature">22°</span>
                        <span className="weather-condition">Partly cloudy<small>H:24° &nbsp; L:16°</small></span>
                      </div>
                      <div className="weather-details"><span>Wind &nbsp; 12 km/h</span><span>Humidity &nbsp; 58%</span></div>
                    </button>

                    <button type="button" className={`section widget widget-card widget-calendar nav-item ${activeId === 'widget-calendar' ? 'is-active' : ''}`} data-nav="widget-calendar" hidden={!enabledWidgets.includes('widget-calendar')} tabIndex={activeId === 'widget-calendar' ? 0 : -1} aria-label={`${weekday}, ${monthYear}`} onClick={() => { setActiveId('widget-calendar'); activateWidget('widget-calendar'); }}>
                      <span className="widget-card-head"><CalendarDays size={20} strokeWidth={2} strokeDasharray="0.1 2.4" /> Calendar <i /></span>
                      <span className="calendar-date">{weekday} <strong>{now.getDate()}</strong></span>
                      <span className="calendar-month">{monthYear}</span>
                      <span className="calendar-weekdays">{['M', 'T', 'W', 'T', 'F', 'S', 'S'].map((day, index) => <span key={index}>{day}</span>)}</span>
                      <span className="calendar-grid">{calendarDays.map((day, index) => <span key={index} className={day === now.getDate() ? 'is-today' : ''}>{day || ''}</span>)}</span>
                    </button>

                    <button type="button" className={`section widget widget-card widget-clock nav-item ${activeId === 'widget-clock' ? 'is-active' : ''}`} data-nav="widget-clock" hidden={!enabledWidgets.includes('widget-clock')} tabIndex={activeId === 'widget-clock' ? 0 : -1} aria-label={`Seconds clock, ${time}:${seconds}`} onClick={() => { setActiveId('widget-clock'); activateWidget('widget-clock'); }}>
                      <span className="widget-card-head"><Clock3 size={20} strokeWidth={2} strokeDasharray="0.1 2.4" /> Seconds clock <i /></span>
                      <span className="seconds-value">{seconds}</span>
                      <span className="seconds-label">seconds</span>
                      <span className="clock-now">{time} <small>local time</small></span>
                    </button>

                    <button type="button" className={`section widget widget-card widget-stocks nav-item ${activeId === 'widget-stocks' ? 'is-active' : ''}`} data-nav="widget-stocks" hidden={!enabledWidgets.includes('widget-stocks')} tabIndex={activeId === 'widget-stocks' ? 0 : -1} aria-label="Stock market" onClick={() => { setActiveId('widget-stocks'); activateWidget('widget-stocks'); }}>
                      <span className="widget-card-head"><TrendingUp size={20} strokeWidth={2} strokeDasharray="0.1 2.4" /> Markets <i /></span>
                      <span className="stock-list">
                        <span><b>S&amp;P 500</b><small>5,842.16</small><em>+0.62%</em></span>
                        <span><b>NASDAQ</b><small>19,218.40</small><em>+1.08%</em></span>
                        <span><b>NIKKEI</b><small>40,281.55</small><em className="is-down">−0.34%</em></span>
                      </span>
                    </button>

                    <button type="button" className={`section widget widget-card widget-kanji nav-item ${activeId === 'widget-kanji' ? 'is-active' : ''}`} data-nav="widget-kanji" hidden={!enabledWidgets.includes('widget-kanji')} tabIndex={activeId === 'widget-kanji' ? 0 : -1} aria-label="Kanji card, 汉字" onClick={() => { setActiveId('widget-kanji'); activateWidget('widget-kanji'); }}>
                      <span className="widget-card-head">汉字 <i /></span>
                      <span className="kanji-glyphs" lang="zh-Hans">汉字</span>
                      <span className="kanji-reading">hàn zì <small>Chinese character</small></span>
                    </button>

                    <button type="button" className={`section widget widget-card widget-ai nav-item ${activeId === 'widget-ai' ? 'is-active' : ''}`} data-nav="widget-ai" hidden={!enabledWidgets.includes('widget-ai')} tabIndex={activeId === 'widget-ai' ? 0 : -1} aria-label="Ask Grok" onClick={() => { setActiveId('widget-ai'); activateWidget('widget-ai'); }}>
                      <span className="widget-card-head"><Sparkles size={20} strokeWidth={2} strokeDasharray="0.1 2.4" /> Grok <i /></span>
                      <span className="ai-mark">Ask anything.</span>
                      <span className="ai-prompt"><span>What should we watch tonight?</span><kbd>↵</kbd></span>
                    </button>

                    <button type="button" className={`section widget widget-card widget-news nav-item ${activeId === 'widget-news' ? 'is-active' : ''}`} data-nav="widget-news" hidden={!enabledWidgets.includes('widget-news')} tabIndex={activeId === 'widget-news' ? 0 : -1} aria-label="Hacker News top stories" onClick={() => { setActiveId('widget-news'); activateWidget('widget-news'); }}>
                      <span className="widget-card-head">Y Combinator · Hacker News <i /></span>
                      <span className="news-list">
                        <span><b>01</b> Show HN: I built a tiny TV launcher</span>
                        <span><b>02</b> The craft of fast, quiet interfaces</span>
                        <span><b>03</b> Why local-first software wins</span>
                      </span>
                    </button>
                    </div>
                  </section>
                )}
              </main>

              <section
                className={`dock-section content-shell ${dockExpanded ? 'is-expanded' : ''} ${dockFlying ? 'is-flying' : ''}`}
                aria-label="Application dock"
                inert={wallpaperOpen || widgetOpen}
                onMouseEnter={() => setDockHovered(true)}
                onMouseLeave={() => setDockHovered(false)}
              >
                <div className="dock-shell">
                  <div className="favorites-grid">
                    {favorites.map((item) => (
                      <AppTile key={item.id} item={item} activeId={activeId} onActivate={setActiveId} onOpen={openItem} />
                    ))}
                    <button
                      className={`app-tile dock-library nav-item ${activeId === 'view-all' ? 'is-active' : ''}`}
                      data-nav="view-all"
                      tabIndex={activeId === 'view-all' ? 0 : -1}
                      aria-label="Open app library"
                      aria-haspopup="dialog"
                      onClick={() => openItem(viewAllItem)}
                    >
                      <span className="favorite-icon"><Grid2X2 size={30} strokeWidth={2} strokeDasharray="0.1 2.3" /></span>
                      <span className="favorite-name">App library</span>
                      <span className="focus-indicator" aria-hidden="true" />
                    </button>
                  </div>
                </div>
              </section>

              <footer className="screen-footer content-shell">
                <div className="preview-status"><span className="status-dot" /> Interactive preview</div>
                <div className="control-hints">
                  <span><span className="key-group"><kbd>←</kbd><kbd>↑</kbd><kbd>↓</kbd><kbd>→</kbd></span> Navigate</span>
                  <span><kbd className="enter-key">enter ↵</kbd> Open</span>
                  <span className="long-press-hint"><kbd>esc</kbd> Back</span>
                </div>
                <span className="design-number">01 / Minimal graphite</span>
              </footer>

              {(wallpaperOpen || widgetOpen) && (
                <div className="wallpaper-backdrop" aria-hidden="true" onClick={() => widgetOpen ? closeWidgetSelector() : closeWallpaperSelector()} />
              )}

              {widgetOpen && (
                <aside className="wallpaper-panel widget-panel" role="dialog" aria-modal="true" aria-labelledby="widget-panel-title">
                  <div className="wallpaper-panel-header">
                    <div>
                      <span className="wallpaper-eyebrow">Home screen</span>
                      <h2 id="widget-panel-title">Widgets</h2>
                    </div>
                    <button type="button" className="wallpaper-close" aria-label="Close widget picker" onClick={closeWidgetSelector}>
                      <X size={20} />
                    </button>
                  </div>
                  <div className="widget-choice-list">
                    {widgetOptions.map((item) => {
                      const added = enabledWidgets.includes(item.id);
                      const navId = `widget-choice-${item.id}`;
                      return (
                        <button
                          type="button"
                          key={item.id}
                          className={`widget-choice nav-item ${activeId === navId ? 'is-active' : ''} ${added ? 'is-added' : ''}`}
                          data-nav={navId}
                          tabIndex={activeId === navId ? 0 : -1}
                          aria-pressed={added}
                          onFocus={() => setActiveId(navId)}
                          onClick={() => toggleWidget(item.id)}
                        >
                          <span><strong>{item.name}</strong><small>{item.detail}</small></span>
                          <em>{added ? 'Remove' : 'Add'}</em>
                        </button>
                      );
                    })}
                  </div>
                  <div className="wallpaper-panel-footer"><kbd>↑</kbd><kbd>↓</kbd> Choose <kbd>enter</kbd> Add / remove <kbd>esc</kbd> Back</div>
                </aside>
              )}

              {wallpaperOpen && (
                <aside className="wallpaper-panel" role="dialog" aria-modal="true" aria-labelledby="wallpaper-title">
                  <div className="wallpaper-panel-header">
                    <div>
                      <span className="wallpaper-eyebrow">Personalize</span>
                      <h2 id="wallpaper-title">Wallpaper</h2>
                    </div>
                    <button type="button" className="wallpaper-close" aria-label="Close wallpaper selector" onClick={closeWallpaperSelector}>
                      <X size={20} />
                    </button>
                  </div>
                  <div className="wallpaper-options">
                    {wallpapers.map((item, index) => (
                      <button
                        type="button"
                        key={item.id}
                        className={`wallpaper-option nav-item ${activeId === `wallpaper-${item.id}` ? 'is-active' : ''} ${wallpaperIndex === index ? 'is-selected' : ''}`}
                        data-nav={`wallpaper-${item.id}`}
                        tabIndex={activeId === `wallpaper-${item.id}` ? 0 : -1}
                        aria-pressed={wallpaperIndex === index}
                        onFocus={() => setActiveId(`wallpaper-${item.id}`)}
                        onClick={() => {
                          setWallpaperIndex(index);
                          setActiveId(`wallpaper-${item.id}`);
                          showToast(`Wallpaper · ${item.name}`);
                        }}
                      >
                        <span className={`wallpaper-thumb ${item.image ? '' : 'is-blank'}`} style={item.image ? { backgroundImage: `url(${item.image})` } : undefined}>
                          {!item.image && <span>OFF</span>}
                        </span>
                        <span className="wallpaper-option-name">{item.name}</span>
                        <span className="wallpaper-selected-dot" aria-hidden="true" />
                      </button>
                    ))}
                  </div>
                  <div className="wallpaper-panel-footer"><kbd>↑</kbd><kbd>↓</kbd> Choose <kbd>esc</kbd> Back</div>
                </aside>
              )}

              {drawerOpen && (
                <section className={`app-drawer ${drawerClosing ? 'is-closing' : ''}`} role="region" aria-labelledby="drawer-title">
                  <div className="drawer-header content-shell">
                    <div>
                      <span className="drawer-eyebrow">App library</span>
                      <h2 id="drawer-title">All apps <span>{drawerApps.length}</span></h2>
                    </div>
                    <button
                      className={`drawer-close nav-item ${activeId === 'drawer-close' ? 'is-active' : ''}`}
                      data-nav="drawer-close"
                      tabIndex={activeId === 'drawer-close' ? 0 : -1}
                      aria-label="Close app library"
                      onClick={closeDrawer}
                    >
                      <X size={20} /> <span>Close</span>
                    </button>
                  </div>
                  <div className="drawer-grid content-shell">
                    {drawerApps.map((item, index) => (
                      <DrawerApp key={item.id} item={item} index={index} activeId={activeId} onActivate={setActiveId} onOpen={openItem} />
                    ))}
                  </div>
                  <div className="drawer-footer content-shell"><kbd>esc</kbd> Back to Home</div>
                </section>
              )}

              <div className={`toast ${toast ? 'is-visible' : ''}`} role="status" aria-live="polite">
                <span className="toast-play"><Play size={14} fill="currentColor" /></span>
                {toast}
              </div>
            </div>
          </div>
          <span className="bezel-brand">NOVA</span>
          <span className="power-led" aria-hidden="true" />
        </div>
        <div className="tv-stand" aria-hidden="true"><span /></div>
      </div>
    </div>
  );
}

export default App;
