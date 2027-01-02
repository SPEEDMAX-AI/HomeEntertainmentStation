import { Frame } from '../components/Frame.jsx';
import { Screen } from '../components/Screen.jsx';
import { Behind } from '../components/underDialog/Behind.jsx';
import { DialogPanel } from '../components/underDialog/DialogPanel.jsx';

// UnderDialogView - the frames that draw a notice over the launcher they came
// from: 06 (cannot play), 52 (live source not answering), 61 (retro game
// blocked), 72 (Android TV unreachable), 81 (input cannot switch), 92 (file
// cannot preview). The launcher stays behind - never black (API.md A3).
//
// It reads a fixture's `screen`:
//   behind   the launcher layer: { topBar, rows } or { page, rows } - see
//            components/underDialog/Behind.jsx. It dims through mock.css
//            `.behind`; `dimmed: true` is the layer's own flag, the 0.42 never
//            comes from the fixture (A2).
//   dialog   { variant: 'cover' | 'plain', cover, icon, title, body, action } -
//            see components/underDialog/DialogPanel.jsx
//
// One focus per frame, on the dialog's action; the layer behind draws none.
// This file is registered in views/index.js by the stage-0 writer (API.md §9);
// the family owns this file and everything under components/underDialog/.
export function UnderDialogView({ frame }) {
  const { behind, dialog } = frame.screen;
  return (
    <Frame caption={frame.caption}>
      <Screen>
        <Behind layer={behind} />
        <DialogPanel {...dialog} />
      </Screen>
    </Frame>
  );
}
