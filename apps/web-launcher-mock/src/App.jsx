import { useCallback, useEffect, useRef, useState } from 'react';
import { Play } from 'lucide-react';
import { Dock } from './components/Dock.jsx';
import { InputCard, MediaCard, SectionHeading } from './components/LauncherCards.jsx';
import { AppLibrary, Backdrop, WallpaperPanel, WidgetPanel } from './components/Overlays.jsx';
import { Toolbar } from './components/Toolbar.jsx';
import { WidgetCollection, getWidgetMessages } from './components/widgets/WidgetCollection.jsx';
import {
  continueWatching,
  dockIds,
  favorites,
  inputs,
  navItems,
  topIds,
  viewAllItem,
  wallpapers,
  widgetOptions,
  drawerApps,
} from './data/launcher.js';
import { useClock } from './hooks/useClock.js';

const ARROW_KEYS = ['ArrowLeft', 'ArrowRight', 'ArrowUp', 'ArrowDown'];
const SIDE_KEYS = ['ArrowLeft', 'ArrowRight'];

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
  const toastTimer = useRef(null);
  const drawerTimer = useRef(null);
  const downTimer = useRef(null);
  const wallpaperReturnFocus = useRef('dune');
  const widgetReturnFocus = useRef('hdmi1');
  const clock = useClock();
  const { now, time, seconds, date, weekday, monthYear } = clock;
  const wallpaper = wallpapers[wallpaperIndex];
  const dockExpanded = dockHovered || activeId === 'view-all' || favorites.some((item) => item.id === activeId);
  const widgetMessages = getWidgetMessages(clock);
  const modalOpen = wallpaperOpen || widgetOpen;

  const showToast = useCallback((message) => {
    window.clearTimeout(toastTimer.current);
    setToast(message);
    toastTimer.current = window.setTimeout(() => setToast(''), 2200);
  }, []);

  const focusItem = useCallback((id) => {
    const element = document.querySelector(`[data-nav="${id}"]`);
    if (!element) return;
    const reducedMotion = window.matchMedia('(prefers-reduced-motion: reduce)').matches;
    element.focus({ preventScroll: true });
    const scroller = element.closest('.media-grid, .drawer-grid, .wallpaper-options, .home-content');
    if (scroller) {
      const elementRect = element.getBoundingClientRect();
      const scrollerRect = scroller.getBoundingClientRect();
      if (scroller.classList.contains('media-grid')) {
        scroller.scrollTo({ left: scroller.scrollLeft + elementRect.left - scrollerRect.left - 8, behavior: reducedMotion ? 'auto' : 'smooth' });
      } else if (elementRect.top < scrollerRect.top || elementRect.bottom > scrollerRect.bottom) {
        scroller.scrollTo({ top: scroller.scrollTop + elementRect.top - scrollerRect.top - 8, behavior: reducedMotion ? 'auto' : 'smooth' });
      }
    }
    setActiveId(id);
  }, []);

  const activateWidget = useCallback((id) => {
    setActiveId(id);
    showToast(widgetMessages[id] || 'Widget opened');
  }, [showToast, widgetMessages]);

  useEffect(() => {
    const onKeyDown = (event) => {
      if (drawerClosing) return;
      const currentNavId = document.activeElement?.dataset.nav || activeId;
      const isBack = event.key === 'Escape' || event.key === 'Backspace';

      if (isBack && widgetOpen) return closeWidgetSelector();
      if (widgetOpen && (event.key === 'Enter' || event.key === ' ')) {
        const widgetId = currentNavId.replace('widget-choice-', '');
        if (widgetOptions.some((item) => item.id === widgetId)) {
          event.preventDefault();
          toggleWidget(widgetId);
        }
        return;
      }
      if (isBack && wallpaperOpen) return closeWallpaperSelector();
      if (wallpaperOpen && (event.key === 'Enter' || event.key === ' ')) {
        const index = wallpapers.findIndex((item) => `wallpaper-${item.id}` === currentNavId);
        if (index >= 0) {
          event.preventDefault();
          setWallpaperIndex(index);
          showToast(`Wallpaper · ${wallpapers[index].name}`);
        }
        return;
      }
      if (event.key.toLowerCase() === 'g' && !drawerOpen && !modalOpen) {
        event.preventDefault();
        openItem(viewAllItem);
        return;
      }
      if (isBack && drawerOpen) {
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
        if (!drawerOpen && !modalOpen && currentNavId.startsWith('widget-') && enabledWidgets.includes(currentNavId)) {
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
      if (!ARROW_KEYS.includes(event.key)) return;
      event.preventDefault();

      if (!drawerOpen && !modalOpen && SIDE_KEYS.includes(event.key)) {
        const topIndex = topIds.indexOf(currentNavId);
        if (topIndex >= 0) {
          const nextId = topIds[topIndex + (event.key === 'ArrowRight' ? 1 : -1)];
          if (nextId) {
            if (nextId === 'tab-home') setActiveTab('home');
            if (nextId === 'tab-watching') setActiveTab('watching');
            focusItem(nextId);
          }
          return;
        }
        const dockIndex = dockIds.indexOf(currentNavId);
        if (dockIndex >= 0) {
          const nextId = dockIds[dockIndex + (event.key === 'ArrowRight' ? 1 : -1)];
          if (nextId) focusItem(nextId);
          return;
        }
      }

      const contentIds = [...inputs, ...continueWatching].map((item) => item.id).concat(Object.keys(widgetMessages));
      if (!drawerOpen && !modalOpen && contentIds.includes(currentNavId) && event.key === 'ArrowUp') {
        focusItem(activeTab === 'home' ? 'tab-home' : 'tab-watching');
        return;
      }

      if (event.key === 'ArrowDown' && !event.repeat && !drawerOpen && !modalOpen) {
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
      const origin = { x: currentRect.left + currentRect.width / 2, y: currentRect.top + currentRect.height / 2 };
      const direction = event.key.replace('Arrow', '').toLowerCase();
      const selector = drawerOpen ? '.app-drawer [data-nav]' : wallpaperOpen ? '.wallpaper-panel [data-nav]' : widgetOpen ? '.widget-panel [data-nav]' : '.launcher [data-nav]';
      const horizontal = direction === 'left' || direction === 'right';
      const candidates = [...document.querySelectorAll(selector)]
        .filter((element) => element.dataset.nav !== currentNavId && !element.hidden)
        .map((element) => {
          const rect = element.getBoundingClientRect();
          return { element, dx: rect.left + rect.width / 2 - origin.x, dy: rect.top + rect.height / 2 - origin.y };
        })
        .filter(({ dx, dy }) => direction === 'left' ? dx < -8 : direction === 'right' ? dx > 8 : direction === 'up' ? dy < -8 : dy > 8)
        .map((candidate) => {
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
  });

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

  useEffect(() => () => {
    window.clearTimeout(toastTimer.current);
    window.clearTimeout(drawerTimer.current);
    window.clearTimeout(downTimer.current);
  }, []);

  const changeTab = (tab) => {
    setActiveTab(tab);
    const target = tab === 'home' ? 'hdmi1' : 'dune';
    setActiveId(target);
    window.setTimeout(() => focusItem(target), 0);
  };

  const openItem = useCallback((item) => {
    if (item.id === 'view-all') {
      window.clearTimeout(drawerTimer.current);
      setDrawerClosing(false);
      setActiveId('drawer-netflix');
      setDrawerOpen(true);
      return;
    }
    if (inputs.some((input) => input.id === item.id)) return showToast(`Switching to ${item.name} · ${item.source}`);
    if (item.id === 'now-playing') return showToast('Playing Nightcall · Kavinsky');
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

  const openWallpaperSelector = () => {
    wallpaperReturnFocus.current = activeId;
    setActiveId(`wallpaper-${wallpaper.id}`);
    setWidgetOpen(false);
    setWallpaperOpen(true);
  };

  const closeWallpaperSelector = useCallback(() => {
    const returnId = wallpaperReturnFocus.current;
    setWallpaperOpen(false);
    setWidgetOpen(false);
    setActiveId(returnId);
    window.setTimeout(() => focusItem(returnId), 0);
  }, [focusItem]);

  const openWidgetSelector = () => {
    widgetReturnFocus.current = activeId;
    setActiveId('widget-choice-widget-weather');
    setWallpaperOpen(false);
    setWidgetOpen(true);
  };

  const closeWidgetSelector = useCallback(() => {
    const returnId = widgetReturnFocus.current;
    setWidgetOpen(false);
    setActiveId(returnId);
    window.setTimeout(() => focusItem(returnId), 0);
  }, [focusItem]);

  const toggleWidget = (widgetId) => {
    const option = widgetOptions.find((item) => item.id === widgetId);
    setEnabledWidgets((current) => current.includes(widgetId) ? current.filter((id) => id !== widgetId) : [...current, widgetId]);
    showToast(option ? `${enabledWidgets.includes(widgetId) ? 'Removed' : 'Added'} · ${option.name}` : 'Widgets updated');
  };

  const chooseWallpaper = (index) => {
    setWallpaperIndex(index);
    setActiveId(`wallpaper-${wallpapers[index].id}`);
    showToast(`Wallpaper · ${wallpapers[index].name}`);
  };

  return (
    <div className="preview-stage is-fullscreen">
      <div className="tv-wrap">
        <div className="television">
          <div className="tv-screen">
            <div className={`launcher ${wallpaper.image ? 'has-wallpaper' : ''}`}>
              {wallpaper.image && <div className="wallpaper" style={{ backgroundImage: `url(${wallpaper.image})` }} />}
              <div className="wallpaper-scrim" />
              <div className="ambient ambient-one" />
              <div className="ambient ambient-two" />

              <Toolbar
                activeId={activeId}
                activeTab={activeTab}
                time={time}
                wallpaperOpen={wallpaperOpen}
                widgetOpen={widgetOpen}
                inert={drawerOpen || modalOpen}
                onTab={changeTab}
                onSearch={() => showToast('Search is not part of this visual preview')}
                onWidgets={openWidgetSelector}
                onWallpaper={openWallpaperSelector}
                onSettings={() => showToast('Settings will live here')}
              />

              <main className={`content home-content widget-board content-shell ${activeTab === 'watching' ? 'is-watching' : ''}`} inert={drawerOpen || modalOpen}>
                {activeTab === 'watching' ? (
                  <section className="section widget continue-section" aria-labelledby="continue-title">
                    <div id="continue-title"><SectionHeading title="Continue watching" meta="04 items" /></div>
                    <div className="media-grid">
                      {continueWatching.map((item) => <MediaCard key={item.id} item={item} activeId={activeId} onActivate={setActiveId} onOpen={openItem} />)}
                    </div>
                  </section>
                ) : (
                  <>
                    <section className="section widget inputs-section" aria-labelledby="inputs-title">
                      <div id="inputs-title"><SectionHeading title="Inputs" meta="02 sources" /></div>
                      <div className="inputs-grid">
                        {inputs.map((item) => <InputCard key={item.id} item={item} activeId={activeId} onActivate={setActiveId} onOpen={openItem} />)}
                      </div>
                    </section>
                    <WidgetCollection enabledWidgets={enabledWidgets} activeId={activeId} clock={clock} onSelect={activateWidget} />
                  </>
                )}
              </main>

              <Dock activeId={activeId} expanded={dockExpanded} flying={dockFlying} inert={modalOpen} onActivate={setActiveId} onOpen={openItem} onHover={setDockHovered} />

              {drawerOpen && <AppLibrary closing={drawerClosing} activeId={activeId} onActivate={setActiveId} onOpen={openItem} onClose={closeDrawer} />}
              {modalOpen && <Backdrop onClick={() => (widgetOpen ? closeWidgetSelector() : closeWallpaperSelector())} />}
              {wallpaperOpen && <WallpaperPanel activeId={activeId} index={wallpaperIndex} onActivate={setActiveId} onChoose={chooseWallpaper} onClose={closeWallpaperSelector} />}
              {widgetOpen && <WidgetPanel activeId={activeId} enabledWidgets={enabledWidgets} onActivate={setActiveId} onToggle={toggleWidget} onClose={closeWidgetSelector} />}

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
