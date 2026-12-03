import {
  Account,
  Address,
  BASE_FEE,
  Contract,
  Keypair,
  TransactionBuilder,
  nativeToScVal,
  rpc,
  scValToNative,
} from "@stellar/stellar-sdk";
import { CONFIG } from "./config";
import { Session, signXdr } from "./wallet";

const server = new rpc.Server(CONFIG.RPC_URL);
const contract = new Contract(CONFIG.CONTRACT_ID);

export interface RollResult {
  roll: number;
  won: boolean;
  streak: number;
  points_earned: number;
  streak_expires_at: number;
}
export interface PlayerStats {
  games: number;
  wins: number;
  best_streak: number;
  points: number;
}
export interface Streak {
  count: number;
  expires_at: number;
}
export interface BoardEntry {
  player: string;
  points: number;
}

/** Lecturas: simulacion sin firmar (cuenta de lectura aleatoria). */
async function read<T>(method: string, ...args: any[]): Promise<T> {
  const source = new Account(Keypair.random().publicKey(), "0");
  const tx = new TransactionBuilder(source, {
    fee: BASE_FEE,
    networkPassphrase: CONFIG.NETWORK_PASSPHRASE,
  })
    .addOperation(contract.call(method, ...args))
    .setTimeout(30)
    .build();
  const sim = await server.simulateTransaction(tx);
  if (rpc.Api.isSimulationError(sim)) throw new Error(sim.error);
  const ret = (sim as rpc.Api.SimulateTransactionSuccessResponse).result?.retval;
  return scValToNative(ret as any) as T;
}

async function write<T>(session: Session, method: string, ...args: any[]): Promise<{ value: T; hash: string }> {
  const account = await server.getAccount(session.address);
  const built = new TransactionBuilder(account, {
    fee: BASE_FEE,
    networkPassphrase: CONFIG.NETWORK_PASSPHRASE,
  })
    .addOperation(contract.call(method, ...args))
    .setTimeout(60)
    .build();
  const prepared = await server.prepareTransaction(built);
  const signed = TransactionBuilder.fromXDR(await signXdr(prepared.toXDR(), session), CONFIG.NETWORK_PASSPHRASE);
  const sent = await server.sendTransaction(signed);
  if (sent.status === "ERROR") throw new Error("La red rechazo la transaccion.");
  let res = await server.getTransaction(sent.hash);
  for (let i = 0; i < 30 && res.status === "NOT_FOUND"; i++) {
    await new Promise((r) => setTimeout(r, 1000));
    res = await server.getTransaction(sent.hash);
  }
  if (res.status !== "SUCCESS") throw new Error("La transaccion no se confirmo.");
  const value = res.returnValue ? (scValToNative(res.returnValue) as T) : (undefined as T);
  return { value, hash: sent.hash };
}

const addr = (a: string) => new Address(a).toScVal();

export const api = {
  play: (s: Session, guess: number) =>
    write<RollResult>(s, "play", addr(s.address), nativeToScVal(guess, { type: "u32" })),
  keepAlive: (s: Session) => write<void>(s, "keep_alive", addr(s.address)),
  stats: (player: string) => read<PlayerStats>("get_stats", addr(player)),
  streak: (player: string) => read<Streak>("get_streak", addr(player)),
  leaderboard: () => read<BoardEntry[]>("leaderboard"),
  global: () => read<[number, number]>("global_stats"),
  latestLedger: async () => (await server.getLatestLedger()).sequence,
};
