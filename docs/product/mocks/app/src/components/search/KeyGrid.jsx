import { FocusRing } from '../FocusRing.jsx';

// KeyGrid - the search alphabet grid (PRD 14: Linux has no IME, so search
// carries its own keys). It types search words only - never an address, a path
// or a password.
//
// Props
//   focus  { id, flag } - the one key that is focused (API.md §8 A1), e.g.
//          { id: 'key:q', flag: 'Focus' }. The light pill, the small brackets
//          and the flag above the key are drawn by `.key.focus` in mock.css.
//
// The grid is fixed UI, not per-frame content, so the alphabet, the stagger and
// the key spans live here rather than in a fixture - the same way the top bar
// owns its Search and Settings labels. Four rows: three letter rows and the
// utility row. `span` names the key width class mock.css defines (160 / 828 /
// 180 / 120 / 200 px); `indent` is the staggered row of a QWERTY grid.
const ROWS = [
  {
    keys: [
      { id: 'q', label: 'Q' }, { id: 'w', label: 'W' }, { id: 'e', label: 'E' },
      { id: 'r', label: 'R' }, { id: 't', label: 'T' }, { id: 'y', label: 'Y' },
      { id: 'u', label: 'U' }, { id: 'i', label: 'I' }, { id: 'o', label: 'O' },
      { id: 'p', label: 'P' },
    ],
  },
  {
    indent: 'mid',
    keys: [
      { id: 'a', label: 'A' }, { id: 's', label: 'S' }, { id: 'd', label: 'D' },
      { id: 'f', label: 'F' }, { id: 'g', label: 'G' }, { id: 'h', label: 'H' },
      { id: 'j', label: 'J' }, { id: 'k', label: 'K' }, { id: 'l', label: 'L' },
    ],
  },
  {
    indent: 'low',
    keys: [
      { id: 'z', label: 'Z' }, { id: 'x', label: 'X' }, { id: 'c', label: 'C' },
      { id: 'v', label: 'V' }, { id: 'b', label: 'B' }, { id: 'n', label: 'N' },
      { id: 'm', label: 'M' },
      // U+232B, the character the frame draws - never an icon (API.md §4).
      { id: 'delete', label: '\u232B', span: 'w3' },
    ],
  },
  {
    keys: [
      { id: 'numbers', label: '123', span: 'w3' },
      { id: 'space', label: 'space', span: 'w2' },
      { id: 'dot', label: '.', span: 'w5' },
      { id: 'dash', label: '-', span: 'w5' },
      { id: 'clear', label: 'Clear', span: 'w4' },
      { id: 'done', label: 'Done', span: 'w4' },
    ],
  },
];

export function KeyGrid({ focus }) {
  return (
    <div className="kb">
      {ROWS.map((row) => (
        <div key={row.keys[0].id} className={row.indent ? `kb-row ${row.indent}` : 'kb-row'}>
          {row.keys.map((key) => {
            const focused = focus?.id === `key:${key.id}`;
            return (
              <span
                key={key.id}
                className={['key', key.span, focused && 'focus'].filter(Boolean).join(' ')}
              >
                {focused ? <FocusRing size="sm" /> : null}
                {focused && focus.flag ? <span className="flag">{focus.flag}</span> : null}
                {key.label}
              </span>
            );
          })}
        </div>
      ))}
    </div>
  );
}
