import { FocusRing } from '../FocusRing.jsx';

// ChannelRow - one channel of a live group (51): the number, the name, the hub's
// now with its progress, and what is next. The row the group page is a list of.
//
// Props
//   number   the channel number the hub sends (live.number); omit it and the
//            column stays empty
//   name     the channel's name
//   now      { title, timeRange, progress } - the hub's programme for now, the
//            range it runs and how far in we are (0-100); or { text } when the
//            hub sent no programme, and the row says so instead of a hole
//   next     { label, title, at } - the programme after this one; null leaves
//            that column empty rather than drawing one nobody sent
//   focus    { id, flag } - this row is the focused one: brackets around the
//            whole row and the light pill whose text is `flag`, e.g.
//            'Focus · OK plays'. Same shape as Card's `focus` (API.md §2); live.css
//            places the pill above the row so it clears the number
//
// The four columns, the row's box, each column's type and the bar are live.css
// `.lv-ch` … `.lv-bar`; nothing here decides a size, a colour or a radius.
export function ChannelRow({ number, name, now, next, focus }) {
  const programme = now?.title ? now : null;

  return (
    <div className={focus ? 'lv-ch focus' : 'lv-ch'} data-focus-id={focus?.id}>
      {focus ? <FocusRing size="lg" /> : null}
      {focus?.flag ? <span className="flag">{focus.flag}</span> : null}
      <span className="n">{number}</span>
      <div className="name">{name}</div>
      <div className="lv-now">
        {programme ? (
          <>
            <div className="t">{programme.title}</div>
            <div className="at">{programme.timeRange}</div>
            <span className="lv-bar">
              <i style={{ width: `${programme.progress}%` }} />
            </span>
          </>
        ) : (
          <div className="lv-none">{now?.text}</div>
        )}
      </div>
      <div className="lv-next">
        {next ? (
          <>
            <div className="lbl">{next.label}</div>
            <div className="t-can">{next.title}</div>
            <div className="at">{next.at}</div>
          </>
        ) : null}
      </div>
    </div>
  );
}
