// PageHead - the two lines that open a settings or PIN page: the breadcrumb
// trail and the page title. 112 and 113 both draw it; it is shared by shape
// with the settings view's pages.
//
// Props
//   kicker  the .caps line, e.g. 'Menu › Settings › Lock screen'
//   title   the h1 .page-title, e.g. 'Set a PIN'
//
// Size, weight, letter-spacing and margins are mock.css `.caps` and
// `.page-title`. The frames' extra `.pin-page-title` is a duplicate of
// `.page-title` (same margin) and carries nothing of its own.
export function PageHead({ kicker, title }) {
  return (
    <>
      <div className="caps">{kicker}</div>
      <h1 className="page-title">{title}</h1>
    </>
  );
}
