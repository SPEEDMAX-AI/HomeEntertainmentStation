// RowHead - the title line every content row carries: the row's name and, to
// its right, the hub's own count.
//
// Props
//   title    the row name, e.g. 'Continue watching'
//   meta     the hub's total for the row (a number or a string); omit for a row
//            that carries no count
//   stale    true draws STALE after the count (the v0.1 hub never sets it)
//   specTag  a spec-tag annotation in the heading flow, e.g. the poster wall's
//            'Poster wall · 6 across · 7 rows · 12 drawn'. Where the pill sits is
//            the sheet's rule (mock.css `.spec-tag`, media.css `.row-head .spec-tag`)
//
// The row-head RULE is not in this file. Type, case, size, tracking, colour and
// the gap to the count are the `.row h2` and `.meta` rules in
// docs/product/mocks/mock.css, so changing how every row head reads is one edit
// there; this component only says what a row head is made of.
export function RowHead({ title, meta, stale, specTag }) {
  return (
    <div className="row-head">
      <h2 className="dot-txt">{title}</h2>
      {meta != null ? <span className="meta">{meta}{stale ? <span className="stale">STALE</span> : null}</span> : null}
      {specTag ? <span className="spec-tag">{specTag}</span> : null}
    </div>
  );
}
