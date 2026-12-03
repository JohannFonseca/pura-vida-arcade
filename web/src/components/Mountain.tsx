import { CAMPS, scoreForCamp } from "../camps";

export type Mood = "idle" | "up" | "fell" | "summit";

/** Mapa vertical de la montana: la cumbre arriba, la base abajo. */
export function Mountain({ camp, best, mood }: { camp: number; best: number; mood: Mood }) {
  const rows = [...CAMPS.keys()].reverse();
  return (
    <ol className={`mountain mood-${mood}`} aria-label="Campamentos del Chirripó">
      {rows.map((i) => {
        const c = CAMPS[i];
        const here = i === camp;
        return (
          <li key={i} className={`camp ${here ? "here" : ""} ${i < camp ? "passed" : ""} ${i <= best && i > 0 ? "reached" : ""}`}>
            <span className="dot" aria-hidden>{here ? "▲" : ""}</span>
            <span className="cname">
              <b>{c.name}</b>
              <small>{c.tag}</small>
            </span>
            <span className="alt">{c.altitude.toLocaleString("es-CR")} m</span>
            <span className="val">{i === 0 ? "" : `${scoreForCamp(i)} pts`}</span>
          </li>
        );
      })}
    </ol>
  );
}
