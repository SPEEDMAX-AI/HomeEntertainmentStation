import { CalendarDays, Clock3, CloudSun, Music2, Sparkles, TrendingUp } from 'lucide-react';
import { SectionHeading } from '../LauncherCards.jsx';

export function getWidgetMessages({ now, time, seconds, date, weekday, monthYear }) {
  return {
    'widget-weather': 'Weather · London · 22° · Partly cloudy',
    'widget-calendar': `${weekday}, ${monthYear} · ${now.getDate()}`,
    'widget-clock': `Seconds clock · ${time}:${seconds}`,
    'widget-stocks': 'Markets · S&P 500 +0.62% · NASDAQ +1.08%',
    'widget-kanji': '汉字 · hàn zì · Chinese character',
    'widget-ai': 'Grok is ready for your question',
    'widget-news': 'Hacker News · Top stories',
    'widget-mini-weather': 'Weather · London · 22° · Partly cloudy',
    'widget-mini-clock': `Clock · ${time}:${seconds}`,
    'widget-mini-date': `${weekday}, ${date}`,
    'widget-mini-music': 'Now playing · Nightcall · Kavinsky',
    'widget-gallery': 'Photo gallery · 4 photos',
  };
}

export function WidgetCollection({ enabledWidgets, activeId, clock, onSelect }) {
  const { now, time, seconds, date, weekday, monthYear, calendarDays } = clock;
  const visible = (id) => enabledWidgets.includes(id);
  const widget = (id, extra = '') => ({
    type: 'button',
    className: `section widget widget-card ${extra} nav-item ${activeId === id ? 'is-active' : ''}`,
    'data-nav': id,
    hidden: !visible(id),
    tabIndex: activeId === id ? 0 : -1,
    onClick: () => onSelect(id),
  });

  if (!enabledWidgets.length) return null;

  return (
    <section className="widgets-collection" aria-labelledby="widgets-title">
      <div id="widgets-title"><SectionHeading title="Widgets" meta={`${String(enabledWidgets.length).padStart(2, '0')} active`} /></div>
      <div className="widgets-collection-grid">

        <button {...widget('widget-weather', 'today-widget')} aria-label="Weather in London">
          <span className="weather-kicker">Weather · London · {date}</span>
          <div className="weather-main">
            <CloudSun className="weather-main-icon" size={64} strokeWidth={1.8} strokeDasharray="0.1 2.2" />
            <span className="weather-temperature">22°</span>
            <span className="weather-condition">Partly cloudy<small>H:24° &nbsp; L:16°</small></span>
          </div>
          <div className="weather-details"><span>Wind &nbsp; 12 km/h</span><span>Humidity &nbsp; 58%</span></div>
        </button>

        <button {...widget('widget-calendar', 'widget-calendar')} aria-label={`${weekday}, ${monthYear}`}>
          <span className="widget-card-head"><CalendarDays size={20} strokeWidth={2} strokeDasharray="0.1 2.4" /> Calendar <i /></span>
          <span className="calendar-date">{weekday} <strong>{now.getDate()}</strong></span>
          <span className="calendar-month">{monthYear}</span>
          <span className="calendar-weekdays">{['M', 'T', 'W', 'T', 'F', 'S', 'S'].map((day, index) => <span key={index}>{day}</span>)}</span>
          <span className="calendar-grid">{calendarDays.map((day, index) => <span key={index} className={day === now.getDate() ? 'is-today' : ''}>{day || ''}</span>)}</span>
        </button>

        <button {...widget('widget-clock', 'widget-clock')} aria-label={`Seconds clock, ${time}:${seconds}`}>
          <span className="widget-card-head"><Clock3 size={20} strokeWidth={2} strokeDasharray="0.1 2.4" /> Seconds clock <i /></span>
          <span className="seconds-value">{seconds}</span>
          <span className="seconds-label">seconds</span>
          <span className="clock-now">{time} <small>local time</small></span>
        </button>

        <button {...widget('widget-stocks', 'widget-stocks')} aria-label="Stock market">
          <span className="widget-card-head"><TrendingUp size={20} strokeWidth={2} strokeDasharray="0.1 2.4" /> Markets <i /></span>
          <span className="stock-list">
            <span><b>S&amp;P 500</b><small>5,842.16</small><em>+0.62%</em></span>
            <span><b>NASDAQ</b><small>19,218.40</small><em>+1.08%</em></span>
            <span><b>NIKKEI</b><small>40,281.55</small><em className="is-down">−0.34%</em></span>
          </span>
        </button>

        <button {...widget('widget-kanji', 'widget-kanji')} aria-label="Kanji card, 汉字">
          <span className="widget-card-head">汉字 <i /></span>
          <span className="kanji-glyphs" lang="zh-Hans">汉字</span>
          <span className="kanji-reading">hàn zì <small>Chinese character</small></span>
        </button>

        <button {...widget('widget-ai', 'widget-ai')} aria-label="Ask Grok">
          <span className="widget-card-head"><Sparkles size={20} strokeWidth={2} strokeDasharray="0.1 2.4" /> Grok <i /></span>
          <span className="ai-mark">Ask anything.</span>
          <span className="ai-prompt"><span>What should we watch tonight?</span><kbd>↵</kbd></span>
        </button>

        <button {...widget('widget-news', 'widget-news')} aria-label="Hacker News top stories">
          <span className="widget-card-head">Y Combinator · Hacker News <i /></span>
          <span className="news-list">
            <span><b>01</b> Show HN: I built a tiny TV launcher</span>
            <span><b>02</b> The craft of fast, quiet interfaces</span>
            <span><b>03</b> Why local-first software wins</span>
          </span>
        </button>

        <button {...widget('widget-mini-weather', 'widget-mini mini-weather')} aria-label="Mini weather, 22 degrees in London">
          <span className="widget-card-head">Weather <i /></span>
          <CloudSun className="mini-weather-icon" size={46} strokeWidth={1.9} strokeDasharray="0.1 2.2" />
          <span className="mini-weather-temp">22°</span>
          <span className="mini-caption">London · Partly cloudy</span>
        </button>

        <button {...widget('widget-mini-clock', 'widget-mini mini-clock')} aria-label={`Mini clock, ${time}`}>
          <span className="widget-card-head">Clock <i /></span>
          <span className="mini-clock-time">{time}<small>{seconds}</small></span>
          <span className="mini-caption">{weekday}</span>
        </button>

        <button {...widget('widget-mini-date', 'widget-mini mini-date')} aria-label={`Mini date, ${weekday}, ${date}`}>
          <span className="widget-card-head">Date <i /></span>
          <span className="mini-date-day">{now.getDate()}</span>
          <span className="mini-caption">{weekday.slice(0, 3)} · {monthYear.slice(0, 3)}</span>
        </button>

        <button {...widget('widget-mini-music', 'widget-mini mini-music')} aria-label="Mini now playing, Nightcall by Kavinsky">
          <span className="widget-card-head">Now playing <i /></span>
          <Music2 className="mini-music-icon" size={38} strokeWidth={1.9} strokeDasharray="0.1 2.2" />
          <span className="mini-music-title">Nightcall</span>
          <span className="mini-caption">Kavinsky</span>
        </button>

        <button {...widget('widget-gallery', 'widget-gallery')} aria-label="Photo gallery, four photos">
          <span className="gallery-grid" aria-hidden="true">
            <img src="/artwork/interstellar.jpg" alt="" draggable="false" />
            <img src="/artwork/the-last-of-us.jpg" alt="" draggable="false" />
            <img src="/artwork/the-batman.jpg" alt="" draggable="false" />
            <img src="/artwork/hdmi-gaming.jpg" alt="" draggable="false" />
          </span>
          <span className="gallery-shade" aria-hidden="true" />
          <span className="gallery-caption">Photo gallery <small>4 photos · 2 × 2</small></span>
          <span className="gallery-red-dot" aria-hidden="true" />
        </button>
      </div>
    </section>
  );
}
