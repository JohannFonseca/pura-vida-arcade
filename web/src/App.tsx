import { useCallback, useEffect, useState } from "react";
import { CONFIG } from "./config";
import { api, BoardEntry, PlayerStats, RollResult, Streak } from "./contract";
import { connectBurner, connectFreighter, disconnect, restoreSession, Session, short } from "./wallet";
import { Dice } from "./components/Dice";
import { StreakMeter } from "./components/StreakMeter";
import { Leaderboard } from "./components/Leaderboard";

const EMPTY_STATS: PlayerStats = { games: 0, wins: 0, best_streak: 0, points: 0 };

export default function App() {
  const [session, setSession] = useState<Session | null>(null);
  const [guess, setGuess] = useState<number>(0);
  const [busy, setBusy] = useState<"connect" | "play" | "keep" | null>(null);
  const [result, setResult] = useState<RollResult | null>(null);
  const [lastGuess, setLastGuess] = useState<number>(0);
  const [stats, setStats] = useState<PlayerStats>(EMPTY_STATS);
  const [streak, setStreak] = useState<Streak>({ count: 0, expires_at: 0 });
  const [board, setBoard] = useState<BoardEntry[]>([]);
  const [global, setGlobal] = useState<[number, number]>([0, 0]);
  const [ledger, setLedger] = useState(0);
  const [tx, setTx] = useState<{ hash: string; label: string } | null>(null);
  const [error, setError] = useState("");

  const refresh = useCallback(async (s: Session | null) => {
    try {
      const [b, g, l] = await Promise.all([api.leaderboard(), api.global(), api.latestLedger()]);
      setBoard(b);
      setGlobal(g);
      setLedger(l);
      if (s) {
        const [st, sk] = await Promise.all([api.stats(s.address), api.streak(s.address)]);
        setStats(st);
        setStreak(sk);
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

  // Reloj de ledgers: avanza cada 5 s y re-sincroniza cada 30 s.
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

  async function play() {
    if (!session || !guess) return;
    setError("");
    setBusy("play");
    setResult(null);
    setLastGuess(guess);
    try {
      const r = await api.play(session, guess);
      setResult(r.value);
      setTx({ hash: r.hash, label: "partida" });
      await refresh(session);
    } catch (e: any) {
      setError(e?.message ?? "La partida fallo.");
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
    } catch (e: any) {
      setError(e?.message ?? "No se pudo extender el TTL.");
    } finally {
      setBusy(null);
    }
  }

  const ledgersLeft = Math.max(0, streak.expires_at - ledger);
  const shownFace = result ? result.roll : guess || 6;

  return (
    <div className="shell">
      <header className="top">
        <div>
          <p className="eyebrow">Pura Vida Bootcamp · Campamento 03</p>
          <h1>Dado del <em>Chirripó</em></h1>
          <p className="lede">
            Adivina la cara del dado. El contrato en Stellar Testnet tira el dado, cuenta tu racha caliente y guarda tu
            historial. Si dejas de jugar, la racha se apaga sola (TTL).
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
                  setStreak({ count: 0, expires_at: 0 });
                  setResult(null);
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
          <h2>La mesa</h2>
          <div className="stage">
            <Dice value={shownFace} rolling={busy === "play"} />
            <div className="verdict" aria-live="polite">
              {busy === "play" && <p className="muted">Firmando y tirando el dado on-chain…</p>}
              {!busy && result && (
                <p className={result.won ? "win" : "lose"}>
                  {result.won
                    ? `¡Acertaste! Salió ${result.roll}. +${result.points_earned} pts`
                    : `Salió ${result.roll}, elegiste ${lastGuess}. La racha se reinicia.`}
                </p>
              )}
              {!busy && !result && <p className="muted">Elige una cara y tira.</p>}
            </div>
          </div>

          <div className="faces" role="radiogroup" aria-label="Tu apuesta">
            {[1, 2, 3, 4, 5, 6].map((n) => (
              <button
                key={n}
                role="radio"
                aria-checked={guess === n}
                className={guess === n ? "face active" : "face"}
                onClick={() => setGuess(n)}
                disabled={busy === "play"}
              >
                <Dice value={n} size="sm" />
              </button>
            ))}
          </div>

          <button className="primary big" disabled={!session || !guess || busy === "play"} onClick={play}>
            {!session ? "Conecta tu billetera para jugar" : busy === "play" ? "Tirando…" : guess ? `Tirar con el ${guess}` : "Elige una cara"}
          </button>

          {tx && (
            <p className="muted txline">
              Última {tx.label}:{" "}
              <a href={CONFIG.EXPLORER_TX + tx.hash} target="_blank" rel="noreferrer">
                {tx.hash.slice(0, 10)}…
              </a>
            </p>
          )}
        </section>

        <aside className="side">
          <section className="card">
            <StreakMeter count={streak.count} ledgersLeft={ledgersLeft} />
          </section>

          <section className="card">
            <h2>Tu historial</h2>
            <dl className="stats">
              <div><dt>Partidas</dt><dd>{stats.games}</dd></div>
              <div><dt>Aciertos</dt><dd>{stats.wins}</dd></div>
              <div><dt>Mejor racha</dt><dd>{stats.best_streak}</dd></div>
              <div><dt>Puntos</dt><dd>{stats.points}</dd></div>
            </dl>
            <button className="ghost" disabled={!session || busy === "keep"} onClick={keepAlive}>
              {busy === "keep" ? "Extendiendo…" : "Mantener vivo mi historial (+30 días TTL)"}
            </button>
          </section>

          <section className="card">
            <h2>Salón de la fama</h2>
            <Leaderboard board={board} me={session?.address} />
            <p className="muted">
              {global[0]} partidas en total · {global[1]} aciertos ·{" "}
              <a href={CONFIG.EXPLORER_CONTRACT + CONFIG.CONTRACT_ID} target="_blank" rel="noreferrer">
                ver contrato
              </a>
            </p>
          </section>
        </aside>
      </main>

      <footer className="foot">
        <p>
          Contrato <code>{short(CONFIG.CONTRACT_ID)}</code> en Stellar Testnet · racha en storage <b>temporal</b>,
          historial y salón de la fama en storage <b>persistente</b>.
        </p>
      </footer>
    </div>
  );
}
