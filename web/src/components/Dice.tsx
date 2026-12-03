const PIPS: Record<number, number[]> = {
  1: [4],
  2: [0, 8],
  3: [0, 4, 8],
  4: [0, 2, 6, 8],
  5: [0, 2, 4, 6, 8],
  6: [0, 2, 3, 5, 6, 8],
};

export function Dice({ value, rolling, size = "lg" }: { value: number; rolling?: boolean; size?: "lg" | "sm" }) {
  const on = new Set(PIPS[value] ?? []);
  return (
    <div className={`dice ${size} ${rolling ? "rolling" : ""}`} aria-label={`Dado mostrando ${value}`} role="img">
      {Array.from({ length: 9 }).map((_, i) => (
        <span key={i} className={on.has(i) ? "pip on" : "pip"} />
      ))}
    </div>
  );
}
