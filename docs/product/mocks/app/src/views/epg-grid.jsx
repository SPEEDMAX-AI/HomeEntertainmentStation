import { Frame } from '../components/Frame.jsx';
import { Screen } from '../components/Screen.jsx';
import { Hint } from '../components/Hint.jsx';
import { PageTitle } from '../components/PageTitle.jsx';
import { EpgGrid } from '../components/epg/EpgGrid.jsx';

// EpgGridView - the `epg-grid` view (frame 63): the live guide, channels down the
// left and time across the top, over the same bare screen 51 uses.
//
// It reads a fixture's `screen`:
//   variant   extra `.screen` classes ('bare' here - no top bar, the page starts
//             higher, as on 51)
//   page      { caps, title, specTag } - the kicker, the page name and its pill
//   slots     the time axis labels, one per half-hour slot
//   channels  EpgGrid channel entries (number, name, programmes)
//   hint      { text, variant } - the footer line and its sheet class ('epg-hint')
//
// Additive to the v0.1 live screens: the channel list with now / next (51) is the
// original, this grid is the second shape for the same data. The pill beside the
// page title is a review annotation, so its placement lives in epg.css rather than
// in the shared PageTitle (smart-home.css owns that rule for 42).
//
// Registered by file name: this file is the `epg-grid` view (API.md §9).
export default function EpgGridView({ frame }) {
  const { screen } = frame;
  const { page, slots, channels, hint } = screen;

  return (
    <Frame caption={frame.caption}>
      <Screen variant={screen.variant}>
        {page?.caps ? <div className="caps">{page.caps}</div> : null}
        {page?.title ? (
          <div className="epg-head">
            <PageTitle title={page.title} specTag={page.specTag} />
          </div>
        ) : null}
        <EpgGrid slots={slots} channels={channels} />
        {hint ? <Hint {...hint} /> : null}
      </Screen>
    </Frame>
  );
}
