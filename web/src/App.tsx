import { useCallback, useEffect, useState } from "react";
import { CONFIG } from "./config";
import { api, BoardEntry, ClimbResult, Expedition, PlayerStats } from "./contract";
import { CAMPS, SUMMIT_BONUS, scoreForCamp } from "./camps";
import { connectBurner, connectFreighter, disconnect, restoreSession, Session, short } from "./wallet";
import { Mountain, Mood } from "./components/Mountain";
import { NightMeter } from "./components/NightMeter";
import { Leaderboard } from "./components/Leaderboard";
import { sfx } from "./sound";

const EMPTY_STATS: PlayerStats = { expeditions: 0, summits: 0, falls: 0, best_camp: 0, points: 0 };
const NO_EXP: Expedition = { camp: 0, steps: 0, expires_at: 0 };

type Busy = "connect" | "safe" | "short" | "cash" | "keep" | null;

export default function App() {
  const [session, setSession] = useState<Session | null>(null);
  const [busy, setBusy] = useState<Busy>(null);
  const [exp, setExp] = useState<Expedition>(NO_EXP);
  const [stats, setStats] = useState<PlayerStats>(EMPTY_STATS);
  const [board, setBoard] = useState<BoardEntry[]>([]);
  const [global, setGlobal] = useState<[number, number, number]>([0, 0, 0]);
  const [ledger, setLedger] = useState(0);
  const [mood, setMood] = useState<Mood>("idle");
  const [message, setMessage] = useState<{ kind: "info" | "win" | "lose"; text: string }>({
    kind: "info",
    text: "Elige tu ruta. El contrato decide si avanzas o caes.",
  });
  const [tx, setTx] = useState<{ hash: string; label: string } | null>(null);
  const [error, setError] = useState("");

  const refresh = useCallback(async (s: Session | null) => {
    try {
      const [b, g, l] = await Promise.all([api.leaderboard(), api.global(), api.latestLedger()]);
      setBoard(b);
      setGlobal(g);
      setLedger(l);
      if (s) {
        const [st, ex] = await Promise.all([api.stats(s.address), api.expedition(s.address)]);
        setStats(st);
        setExp(ex);
      }
    } catch (e: any) {
      setError(e?.message ?? "No se pudo leer la red.");
    }
  }, []);

  useEffect(() => {
    restoreSession().then((s) => {
      setSession(s);
      refresh(s);
    });
  }, [refresh]);

  useEffect(() => {
    const tick = setInterval(() => setLedger((l) => (l ? l + 1 : l)), CONFIG.SECONDS_PER_LEDGER * 1000);
    const sync = setInterval(() => refresh(session), 30000);
    return () => {
      clearInterval(tick);
      clearInterval(sync);
    };
  }, [refresh, session]);

  async function connect(kind: "freighter" | "burner") {
    setError("");
    setBusy("connect");
    try {
      const s = kind === "freighter" ? await connectFreighter() : await connectBurner();
      setSession(s);
      await refresh(s);
    } catch (e: any) {
      setError(e?.message ?? "No se pudo conectar.");
    } finally {
      setBusy(null);
    }
  }

  async function climb(route: 0 | 1) {
    if (!session) return;
    setError("");
    setBusy(route === 0 ? "safe" : "short");
    setMood("idle");
    const before = exp.camp;
    try {
      const r = await api.climb(session, route);
      const res: ClimbResult = r.value;
      setTx({ hash: r.hash, label: "paso" });
      if (res.outcome === 0) {
        setMood("fell");
        sfx.fall();
        setMessage({
          kind: "lose",
          text: `¡Caíste! Tirada ${res.roll} contra ${res.chance} % de éxito. Perdiste el avance desde ${CAMPS[before].name}.`,
        });
      } else if (res.outcome === 2) {
        setMood("summit");
        sfx.summit();
        setMessage({
          kind: "win",
          text: `¡CUMBRE DEL CHIRRIPÓ! 3 821 m. Cobro automático: +${res.points_banked} pts (incluye +${SUMMIT_BONUS} de bono).`,
        });
      } else {
        setMood("up");
        sfx.up();
        setMessage({
          kind: "win",
          text: `Avanzaste a ${CAMPS[res.camp].name} (${res.altitude.toLocaleString("es-CR")} m). Tirada ${res.roll} contra ${res.chance} %.`,
        });
      }
      await refresh(session);
    } catch (e: any) {
      setError(e?.message ?? "El paso falló.");
    } finally {
      setBusy(null);
    }
  }

  async function cashOut() {
    if (!session) return;
    setError("");
    setBusy("cash");
    try {
      const r = await api.cashOut(session);
      setTx({ hash: r.hash, label: "cobro" });
      setMood("idle");
      sfx.cash();
      setMessage({ kind: "win", text: `Bajaste sano y salvo. Guardaste +${r.value} pts en tu historial.` });
      await refresh(session);
    } catch (e: any) {
      setError(e?.message ?? "No se pudo cobrar.");
    } finally {
      setBusy(null);
    }
  }

  async function keepAlive() {
    if (!session) return;
    setError("");
    setBusy("keep");
    try {
      const r = await api.keepAlive(session);
      setTx({ hash: r.hash, label: "keep_alive" });
      setMessage({ kind: "info", text: "TTL de tu historial y del salón de la fama extendido ~30 días." });
    } catch (e: any) {
      setError(e?.message ?? "No se pudo extender el TTL.");
    } finally {
      setBusy(null);
    }
  }

  const ledgersLeft = Math.max(0, exp.expires_at - ledger);
  const active = exp.camp > 0 && ledgersLeft > 0;
  const camp = active ? exp.camp : 0;
  const atRisk = active ? scoreForCamp(camp) : 0;
  const disabled = !session || busy !== null;

  return (
    <div className="shell">
      <header className="top">
        <div>
          <p className="eyebrow">Pura Vida Bootcamp · Campamento 03 · Stellar Testnet</p>
          <h1>Escalada al <em>Chirripó</em></h1>
          <p className="lede">
            Sube por los campamentos reales del bootcamp. Cada paso lo decide el contrato: sendero seguro o atajo
            peligroso. Cobra a tiempo o arriésgalo todo por la cumbre.
          </p>
        </div>
        <div className="wallet">
          {session ? (
            <>
              <span className="chip">{session.mode === "freighter" ? "Freighter" : "Billetera de prueba"}</span>
              <code>{short(session.address)}</code>
              <button
                className="ghost"
                onClick={() => {
                  disconnect();
                  setSession(null);
                  setStats(EMPTY_STATS);
                  setExp(NO_EXP);
                  setMood("idle");
                }}
              >
                Salir
              </button>
            </>
          ) : (
            <>
              <button className="primary" disabled={busy === "connect"} onClick={() => connect("freighter")}>
                {busy === "connect" ? "Conectando…" : "Conectar Freighter"}
              </button>
              <button className="ghost" disabled={busy === "connect"} onClick={() => connect("burner")}>
                Billetera de prueba
              </button>
            </>
          )}
        </div>
      </header>

      {error && <div className="alert" role="alert">{error}</div>}

      <main className="grid">
        <section className="card arena">
          <div className="arena-grid">
            <Mountain camp={camp} best={stats.best_camp} mood={mood} />
            <div className="controls">
              <h2>{active ? CAMPS[camp].name : "Listo para salir de San Gerardo"}</h2>
              <p className="stakes">
                {active ? (
                  <>
                    Llevas <b>{atRisk} pts</b> en juego. Si caes, los pierdes.
                  </>
                ) : (
                  <>Aún no has salido. Los puntos se ganan al cobrar o al llegar a la cumbre.</>
                )}
              </p>

              <button className="route safe" disabled={disabled} onClick={() => climb(0)}>
                <span className="r-title">{busy === "safe" ? "Subiendo…" : "Sendero seguro"}</span>
                <span className="r-sub">75 % de éxito · +1 campamento</span>
              </button>
              <button className="route risky" disabled={disabled} onClick={() => climb(1)}>
                <span className="r-title">{busy === "short" ? "Trepando…" : "Atajo por la cresta"}</span>
                <span className="r-sub">45 % de éxito · +2 campamentos</span>
              </button>
              <button className="route cash" disabled={disabled || !active} onClick={cashOut}>
                <span className="r-title">{busy === "cash" ? "Bajando…" : "Cobrar y bajar"}</span>
                <span className="r-sub">{active ? `Guardar +${atRisk} pts` : "Necesitas llegar a un campamento"}</span>
              </button>
              {!session && <p className="muted">Conecta tu billetera para empezar la escalada.</p>}

              <p className={`verdict ${message.kind}`} aria-live="polite">{message.text}</p>
              {tx && (
                <p className="muted">
                  Última tx ({tx.label}):{" "}
                  <a href={CONFIG.EXPLORER_TX + tx.hash} target="_blank" rel="noreferrer">
                    {tx.hash.slice(0, 10)}…
                  </a>
                </p>
              )}
            </div>
          </div>
        </section>

        <aside className="side">
          <section className="card">
            <NightMeter active={active} ledgersLeft={ledgersLeft} />
          </section>

          <section className="card">
            <h2>Tu historial</h2>
            <dl className="stats">
              <div><dt>Puntos</dt><dd>{stats.points}</dd></div>
              <div><dt>Cumbres</dt><dd>{stats.summits}</dd></div>
              <div><dt>Caídas</dt><dd>{stats.falls}</dd></div>
              <div><dt>Mejor camp.</dt><dd>{stats.best_camp}</dd></div>
            </dl>
            <button className="ghost" disabled={!session || busy !== null} onClick={keepAlive}>
              {busy === "keep" ? "Extendiendo…" : "Mantener vivo mi historial (+30 días TTL)"}
            </button>
          </section>

          <section className="card">
            <h2>Salón de la fama</h2>
            <Leaderboard board={board} me={session?.address} />
            <p className="muted">
              {global[0]} pasos · {global[1]} caídas · {global[2]} cumbres ·{" "}
              <a href={CONFIG.EXPLORER_CONTRACT + CONFIG.CONTRACT_ID} target="_blank" rel="noreferrer">
                ver contrato
              </a>
            </p>
          </section>
        </aside>
      </main>

      <footer className="foot">
        <p>
          Contrato <code>{short(CONFIG.CONTRACT_ID)}</code> · expedición en storage <b>temporal</b> (si te duermes, cae
          la noche) · historial y salón de la fama en storage <b>persistente</b>.
        </p>
      </footer>
    </div>
  );
}
