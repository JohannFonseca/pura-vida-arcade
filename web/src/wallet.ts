import {
  isConnected,
  requestAccess,
  getAddress,
  getNetwork,
  signTransaction,
} from "@stellar/freighter-api";
import { Keypair, StrKey } from "@stellar/stellar-sdk";
import { CONFIG } from "./config";

export type WalletMode = "freighter" | "burner";

export interface Session {
  address: string;
  mode: WalletMode;
}

const BURNER_KEY = "pva_burner_secret_v1";
const MODE_KEY = "pva_mode_v1";

function burnerKeypair(): Keypair {
  const saved = localStorage.getItem(BURNER_KEY);
  if (saved && StrKey.isValidEd25519SecretSeed(saved)) return Keypair.fromSecret(saved);
  const kp = Keypair.random();
  localStorage.setItem(BURNER_KEY, kp.secret());
  return kp;
}

export async function freighterAvailable(): Promise<boolean> {
  try {
    const r = await isConnected();
    return Boolean(!r.error && r.isConnected);
  } catch {
    return false;
  }
}

export async function connectFreighter(): Promise<Session> {
  if (!(await freighterAvailable())) {
    throw new Error("No se detecto Freighter. Instalalo o usa la billetera de prueba instantanea.");
  }
  const r = await requestAccess();
  if (r.error || !r.address) {
    throw new Error(typeof r.error === "string" ? r.error : r.error?.message || "Freighter rechazó la conexión.");
  }
  const net = await getNetwork();
  if (!net.error && net.networkPassphrase && net.networkPassphrase !== CONFIG.NETWORK_PASSPHRASE) {
    throw new Error(`Freighter está en ${net.network || "otra red"}. Cámbialo a TESTNET y vuelve a conectar.`);
  }
  localStorage.setItem(MODE_KEY, "freighter");
  return { address: r.address, mode: "freighter" };
}

/** Billetera desechable de Testnet: se crea en el navegador y se fondea con Friendbot. */
export async function connectBurner(): Promise<Session> {
  const kp = burnerKeypair();
  const acct = await fetch(`${CONFIG.HORIZON_URL}/accounts/${kp.publicKey()}`);
  if (acct.status === 404) {
    const fb = await fetch(`${CONFIG.FRIENDBOT_URL}?addr=${kp.publicKey()}`);
    if (!fb.ok) throw new Error("Friendbot no pudo fondear la billetera de prueba.");
  }
  localStorage.setItem(MODE_KEY, "burner");
  return { address: kp.publicKey(), mode: "burner" };
}

export async function restoreSession(): Promise<Session | null> {
  const mode = localStorage.getItem(MODE_KEY) as WalletMode | null;
  if (mode === "burner") return connectBurner().catch(() => null);
  if (mode === "freighter" && (await freighterAvailable())) {
    const r = await getAddress();
    if (!r.error && r.address) return { address: r.address, mode: "freighter" };
  }
  return null;
}

export function disconnect() {
  localStorage.removeItem(MODE_KEY);
}

/** Firma el XDR de una transaccion y devuelve el XDR firmado. */
export async function signXdr(xdr: string, session: Session): Promise<string> {
  if (session.mode === "burner") {
    const { TransactionBuilder } = await import("@stellar/stellar-sdk");
    const tx = TransactionBuilder.fromXDR(xdr, CONFIG.NETWORK_PASSPHRASE);
    tx.sign(burnerKeypair());
    return tx.toXDR();
  }
  const r = await signTransaction(xdr, {
    networkPassphrase: CONFIG.NETWORK_PASSPHRASE,
    address: session.address,
  });
  if (r.error || !r.signedTxXdr) {
    throw new Error(typeof r.error === "string" ? r.error : r.error?.message || "Firma cancelada.");
  }
  return r.signedTxXdr;
}

export function short(a: string): string {
  return a && a.length > 12 ? `${a.slice(0, 5)}…${a.slice(-5)}` : a || "";
}
