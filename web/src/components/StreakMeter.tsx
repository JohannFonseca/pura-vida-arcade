import { CONFIG } from "../config";

/** Muestra la racha caliente y cuanto TTL (storage TEMPORARY) le queda. */
export function StreakMeter({ count, ledgersLeft }: { count: number; ledgersLeft: number }) {
  const alive = count > 0 && ledgersLeft > 0;
  const pct = alive ? Math.min(100, (ledgersLeft / CONFIG.STREAK_TTL) * 100) : 0;
  const mins = Math.floor((ledgersLeft * CONFIG.SECONDS_PER_LEDGER) / 60);
  const mult = Math.min(Math.max(count, 1), CONFIG.MAX_MULTIPLIER);
  return (
    <div className={`streak ${alive ? "hot" : "cold"}`}>
      <div className="streak-top">
        <span className="streak-label">Racha caliente</span>
        <strong className="streak-count">{alive ? `${count}x` : "apagada"}</strong>
      </div>
      <div className="bar" aria-hidden>
        <div className="bar-fill" style={{ width: `${pct}%` }} />
      </div>
      <p className="muted">
        {alive
          ? `Se apaga sola en ~${mins} min (${ledgersLeft} ledgers). Cada acierto vale ${10 * mult} pts.`
          : "Acierta para encenderla. Vive en storage temporal: si no juegas, el TTL la borra."}
      </p>
    </div>
  );
}
