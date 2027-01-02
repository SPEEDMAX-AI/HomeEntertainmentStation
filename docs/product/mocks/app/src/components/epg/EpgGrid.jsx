import { EpgCell } from './EpgCell.jsx';

// EpgGrid - the guide: a time axis over one row per channel, the programmes of a
// row sitting in slots on that axis.
//
// Props
//   slots      the time axis labels, one per half-hour slot ('22:00', '22:30'...);
//              their count is the window's width in slots, which is the only
//              number the grid takes from the fixture (epg.css `--epg-slots`)
//   channels   one entry per channel: { number, name, programmes, empty }
//                programmes  EpgCell props in order, each with its `span`; the
//                            channel's programmes run back to back from the first
//                            slot, so the fixture carries durations, not positions
//                empty       the words a channel with no programme info says; the
//                            cell then spans the window and carries `noEpg`
//
// The channel column and the slots are epg.css `.epg-row`; nothing here decides a
// width, a colour or a radius. The grid is read-only except for the one cell the
// fixture gives a `focus` to: moving along a row lands on one programme.
export function EpgGrid({ slots = [], channels = [] }) {
  return (
    <div className="epg" style={{ '--epg-slots': slots.length }}>
      <div className="epg-row epg-axis">
        <span className="epg-corner" />
        {slots.map((slot) => <span key={slot} className="epg-tick">{slot}</span>)}
      </div>
      {channels.map((channel) => (
        <div key={channel.number ?? channel.name} className="epg-row">
          <div className="epg-ch">
            {channel.number != null ? <span className="n">{channel.number}</span> : null}
            <span className="name">{channel.name}</span>
          </div>
          {channel.programmes?.length ? (
            (channel.programmes ?? []).map((programme, index) => (
              <EpgCell key={programme.focus?.id ?? programme.title ?? index} {...programme} />
            ))
          ) : (
            <EpgCell title={channel.empty} span={slots.length} noEpg />
          )}
        </div>
      ))}
    </div>
  );
}
