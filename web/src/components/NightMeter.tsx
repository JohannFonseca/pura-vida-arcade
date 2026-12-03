import { CONFIG } from "../config";

/** Cuenta regresiva del TTL de la expedicion (storage TEMPORARY). */
export function NightMeter({ active, ledgersLeft }: { active: boolean; ledgersLeft: number }) {
  const alive = active && ledgersLeft > 0;
  const pct = alive ? Math.min(100, (ledgersLeft / CONFIG.EXPEDITION_TTL) * 100) : 0;
  const mins = Math.max(0, Math.floor((ledgersLeft * CONFIG.SECONDS_PER_LEDGER) / 60));
  return (
    <div className={`night ${alive ? "on" : "off"}`}>
      <div className="night-top">
        <span className="night-label">Antes de que caiga la noche</span>
        <strong>{alive ? `~${mins} min` : "sin expedición"}</strong>
      </div>
      <div className="bar" aria-hidden>
        <div className="bar-fill" style={{ width: `${pct}%` }} />
      </div>
      <p className="muted">
        {alive
          ? `Tu expedición vive en storage temporal (${ledgersLeft} ledgers de TTL). Si no das otro paso, se borra sola y pierdes el avance.`
          : "Da un paso para empezar. Tu expedición es temporal: dormirse en la montaña cuesta caro."}
      </p>
    </div>
  );
}
