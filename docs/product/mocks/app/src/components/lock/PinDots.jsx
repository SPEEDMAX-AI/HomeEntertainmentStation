// PinDots - the PIN dots under the lock header: hollow until the digit is in
// (lock.css `.pin-dot` / `.pin-dot.on`).
//
// Props
//   length  how many dots, 4
//   filled  how many are filled, 0..length
//
// Size, gap and the two looks are lock.css; nothing here decides one.
export function PinDots({ length, filled }) {
  return (
    <div className="lock-dots">
      {Array.from({ length }, (_, index) => (
        <span key={index} className={index < filled ? 'pin-dot on' : 'pin-dot'} />
      ))}
    </div>
  );
}
