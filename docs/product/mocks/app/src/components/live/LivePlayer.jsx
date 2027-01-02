import { asset } from '../../assets.js';

// LivePlayer - fullscreen live (53): the picture, the veil that keeps the words
// readable, the on-air mark with the channel, and the hub's now / next strip.
// No seek bar and no pause on live in v0.2.
//
// Props
//   picture  asset path tail for the full-bleed still, e.g.
//            'artwork/hdmi-sports.jpg' (see assets.js)
//   pill     the on-air word, 'Live'; live.css uppercases it into the pill
//   channel  { number, name } - the number the hub sent, then the channel name
//   now      { title, timeRange } - the programme that is on
//   next     { label, title, at } - the programme after it
//
// The veil is live.css `.lv-shade` (the frame mixes --bg with transparent so the
// still shows through, unlike mock.css's flat --mock-veil), and the marks are
// `.lv-on-air` / `.lv-live` / `.lv-strip`; nothing here decides a colour or a
// size.
export function LivePlayer({ picture, pill = 'Live', channel, now, next }) {
  return (
    <>
      <div className="stage">
        <img src={asset(picture)} alt="" />
      </div>
      <div className="lv-shade" />
      <div className="lv-on-air">
        <span className="lv-live">
          <span className="dot" />
          {pill}
        </span>
        <span className="chn">
          <b>{channel.number}</b>
          {channel.name}
        </span>
      </div>
      <div className="lv-strip">
        <div>
          <div className="now-t">{now.title}</div>
          <div className="now-m">{now.timeRange}</div>
        </div>
        <div className="nx">
          <div className="lbl">{next.label}</div>
          <div className="t-can">{next.title}</div>
          <div className="at">{next.at}</div>
        </div>
      </div>
    </>
  );
}
