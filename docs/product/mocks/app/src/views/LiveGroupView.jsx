import { Frame } from '../components/Frame.jsx';
import { Screen } from '../components/Screen.jsx';
import { Hint } from '../components/Hint.jsx';
import { PageTitle } from '../components/PageTitle.jsx';
import { ChannelRow } from '../components/live/ChannelRow.jsx';

// LiveGroupView - one group's channels (51), reached from a live row's viewAll
// card on 50: a bare screen (no top bar), the group's name, the channel list and
// the footer line. Owned by batch l (API.md §9).
//
// It reads a fixture's `screen`:
//   variant   extra `.screen` classes ('bare' here)
//   page      { caps, title } - the kicker and the group name
//   channels  ChannelRow props (see components/live/ChannelRow.jsx), in order
//   hint      { text, variant } - the footer line and its sheet class ('lv-hint')
//
// Everything about how it looks is live.css / mock.css; the page title and the
// footer line are the shared PageTitle / Hint, so their type and spacing stay
// one edit for every page that has them.
export function LiveGroupView({ frame }) {
  const { screen } = frame;
  const { page, channels = [], hint } = screen;

  return (
    <Frame caption={frame.caption}>
      <Screen variant={screen.variant}>
        {page?.caps ? <div className="caps">{page.caps}</div> : null}
        {page?.title ? <PageTitle title={page.title} specTag={page.specTag} /> : null}
        <div className="lv-list">
          {channels.map((channel, index) => (
            <ChannelRow key={channel.number ?? index} {...channel} />
          ))}
        </div>
        {hint ? <Hint {...hint} /> : null}
      </Screen>
    </Frame>
  );
}

export default LiveGroupView;
