// PinDots - the row of dots over a PIN pad: hollow until the digit is in.
//
// Props
//   length  how many dots the PIN has (4 in every v0.2 PIN frame)
//   filled  how many digits are typed so far
//
// Size, gap and the hollow/filled colours are lock.css `.lock-dots`, `.pin-dot`
// and `.pin-dot.on`.
export function PinDots({ length = 4, filled = 0 }) {
  return (
    <div className="lock-dots">
      {Array.from({ length }, (_, index) => (
        <span key={index} className={index < filled ? 'pin-dot on' : 'pin-dot'} />
      ))}
    </div>
  );
}
