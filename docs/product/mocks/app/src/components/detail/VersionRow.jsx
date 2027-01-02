// VersionRow - one read-only version in the detail page's rail (`.ver`).
//
// Props
//   label    the resolution, e.g. '2160p'
//   detail   the second line at the right end (`<small>`), e.g. 'HDR · Default'
//   default  true: the version the hub would play for this box — the accent
//            border and the accent dot before the label (`.ver.default`)
//
// The rail is read-only in v0.2 (API.md §3 `item-detail`): the frame draws no
// focus on a version. Box, border and type are media.css `.ver`.
export function VersionRow({ label, detail, default: isDefault }) {
  return (
    <div className={isDefault ? 'ver default' : 'ver'}>
      {isDefault ? <span className="accent-dot" /> : null}
      {label}
      {detail ? <small>{detail}</small> : null}
    </div>
  );
}
