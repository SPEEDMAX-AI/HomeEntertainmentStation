// PageHead - the two lines every settings page opens with: the kicker (`.caps`)
// and the page title (`.page-title`).
//
// Props
//   kicker  the setting's place in the menu: 'Settings', 'Menu › Settings',
//           'Menu › Settings › Plugins'. A fixture writes `page: { kicker, title }`
//   title   the page name, e.g. 'Content sources'
//
// Type, size, colour and the gap between the two are mock.css `.caps` and
// `.page-title`.
export function PageHead({ kicker, title }) {
  return (
    <>
      {kicker ? <div className="caps">{kicker}</div> : null}
      <h1 className="page-title">{title}</h1>
    </>
  );
}
