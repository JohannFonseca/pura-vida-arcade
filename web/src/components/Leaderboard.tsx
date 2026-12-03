import { BoardEntry } from "../contract";
import { short } from "../wallet";

export function Leaderboard({ board, me }: { board: BoardEntry[]; me?: string }) {
  return (
    <ol className="board">
      {board.length === 0 && <li className="muted">Aun nadie. Se el primero en la cumbre.</li>}
      {board.map((e, i) => (
        <li key={e.player} className={e.player === me ? "me" : ""}>
          <span className="rank">{i + 1}</span>
          <span className="who">{short(e.player)}{e.player === me ? " (vos)" : ""}</span>
          <span className="pts">{e.points} pts</span>
        </li>
      ))}
    </ol>
  );
}
