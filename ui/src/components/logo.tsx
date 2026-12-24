/** The Cyrano mark, in the color of the text around it: a rose in one line that closes on itself
 *  in petals, for Roxane. The app icon and `docs/logo.svg` have the same drawing. */
export function Logo({ className }: { className?: string }) {
  return (
    <svg
      aria-hidden="true"
      viewBox="4 4 92 92"
      fill="none"
      stroke="currentColor"
      strokeWidth={7.5}
      strokeLinecap="round"
      className={className}
    >
      <circle cx="50" cy="50" r="42" />
      <path
        transform="rotate(16 50 50)"
        d="M8 50A34.5 34.5 0 0 1 77 50A26 26 0 1 1 27.83 38.2A14.5 14.5 0 0 1 48.26 32.38A26 26 0 0 1 49.64 75.96"
      />
    </svg>
  );
}
