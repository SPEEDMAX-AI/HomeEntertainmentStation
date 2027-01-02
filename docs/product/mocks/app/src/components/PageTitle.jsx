// PageTitle - a page's own heading (`.page-title`), with the optional spec-tag
// that sits in its flow (12.0·42 "nas-01"). Where the pill lands is the sheet's
// rule - smart-home.css `.page-title .spec-tag`; the type and the 52 px size are
// mock.css `.page-title`.
//
// Props
//   title    the heading, e.g. 'nas-01'
//   specTag  optional pill, e.g. 'Source, not a file browser'
//
// The `rows` view draws it above the rows for a page (42). Pass 2's settings
// PageHead reuses it under its `.caps` line, and the media pages use it too.
export function PageTitle({ title, specTag }) {
  return (
    <h1 className="page-title">{title}{specTag ? <span className="spec-tag">{specTag}</span> : null}</h1>
  );
}
