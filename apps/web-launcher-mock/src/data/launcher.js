import {
  AppWindow,
  Cable,
  CircleHelp,
  Clapperboard,
  Compass,
  Download,
  Gamepad2,
  Grid2X2,
  Library,
  Moon,
  Music2,
  ShoppingBag,
  SlidersHorizontal,
  Tv,
} from 'lucide-react';

export const favorites = [
  { id: 'netflix', name: 'Netflix', brand: 'netflix', color: '#e50914' },
  { id: 'youtube', name: 'YouTube', brand: 'youtube', color: '#ff0033' },
  { id: 'prime', name: 'Prime Video', brand: 'prime', color: '#00a8e1' },
  { id: 'plex', name: 'Plex', brand: 'plex', color: '#e5a00d' },
  { id: 'disney', name: 'Disney+', brand: 'disney', color: '#72a5ff' },
  { id: 'spotify', name: 'Spotify', brand: 'spotify', color: '#1ed760' },
];

export const continueWatching = [
  { id: 'dune', name: 'Dune: Part Two', image: '/artwork/dune-part-two.jpg', source: 'Max', episode: '2h 1m left', detail: '2024 · Sci-Fi', progress: 32, color: '#e5a00d' },
  { id: 'last-of-us', name: 'The Last of Us', image: '/artwork/the-last-of-us.jpg', source: 'Max', episode: 'S1 E6 · 18m left', detail: 'Kin', progress: 68, color: '#9db7a0' },
  { id: 'batman', name: 'The Batman', image: '/artwork/the-batman.jpg', source: 'Max', episode: '1h 12m left', detail: '2022 · Crime', progress: 61, color: '#e47442' },
  { id: 'interstellar', name: 'Interstellar', image: '/artwork/interstellar.jpg', source: 'Prime Video', episode: '48m left', detail: '2014 · Sci-Fi', progress: 74, color: '#c5d9e8' },
];

export const inputs = [
  { id: 'hdmi1', name: 'HDMI 1', source: 'PlayStation 5', image: '/artwork/hdmi-gaming.jpg', status: 'Playing', icon: Gamepad2 },
  { id: 'hdmi2', name: 'HDMI 2', source: 'Live TV', image: '/artwork/hdmi-sports.jpg', status: 'Live', icon: Tv },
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

export const wallpapers = [
  { id: 'spectrum', name: 'Spectrum · 6 images', image: '/wallpapers/mixed-6.jpg' },
  { id: 'quintet', name: 'Quintet · 5 images', image: '/wallpapers/mixed-5.jpg' },
  { id: 'quartet', name: 'Quartet · 4 images', image: '/wallpapers/mixed-4.jpg' },
  { id: 'triad', name: 'Triad · 3 images', image: '/wallpapers/mixed-3.jpg' },
  { id: 'duo', name: 'Duo · 2 images', image: '/wallpapers/mixed-2.jpg' },
  { id: 'graphite', name: 'Blank · Wallpaper off', image: null },
];

export const widgetOptions = [
  { id: 'widget-weather', name: 'Weather', detail: 'London · 22° · Partly cloudy' },
  { id: 'widget-calendar', name: 'Date & calendar', detail: 'Today, weekday and month' },
  { id: 'widget-clock', name: 'Seconds clock', detail: 'Live digital seconds' },
  { id: 'widget-stocks', name: 'Stock market', detail: 'S&P 500 · NASDAQ · NIKKEI' },
  { id: 'widget-kanji', name: '汉字 Kanji', detail: 'Character, pinyin and meaning' },
  { id: 'widget-ai', name: 'Grok AI', detail: 'Ask anything prompt' },
  { id: 'widget-news', name: 'Hacker News', detail: 'Top technology stories' },
  { id: 'widget-mini-weather', name: 'Mini weather', detail: 'Small square weather card' },
  { id: 'widget-mini-clock', name: 'Mini clock', detail: 'Small square digital clock' },
  { id: 'widget-mini-date', name: 'Mini date', detail: 'Small square day and date' },
  { id: 'widget-mini-music', name: 'Mini now playing', detail: 'Small square music card' },
  { id: 'widget-gallery', name: 'Photo gallery', detail: 'Photo collage · 2 columns × 2 rows' },
];

export const viewAllItem = { id: 'view-all', name: 'App library', icon: Grid2X2, color: '#c8102e' };
export const nowPlayingItem = { id: 'now-playing', name: 'Nightcall' };
export const navItems = [...favorites, ...inputs, ...continueWatching, viewAllItem];
export const drawerApps = [...favorites, ...allApps, ...moreApps].map((item) => ({ ...item, id: `drawer-${item.id}` }));
export const topIds = ['tab-home', 'tab-watching', 'system-search', 'system-widgets', 'system-wallpaper', 'system-settings'];
export const dockIds = [...favorites.map((item) => item.id), 'view-all'];
