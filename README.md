# Pura Vida Arcade: Dado del Chirripó

Minijuego completo en **Stellar Testnet** para el **Campamento 03** del Pura Vida Bootcamp (Oppia Climb).
Un contrato Soroban en Rust tira el dado, cuenta tu racha y guarda tu historial; un frontend en React deja conectar
la wallet, jugar y ver el resultado.

| | |
| :-- | :-- |
| **Juego en vivo** | https://johannfonseca.github.io/pura-vida-arcade/ |
| **Contrato (Testnet)** | `CBJYV6ITTPW2ZOZ67PJ23LHCO2QM6ER7MPANLRBK2RCB2OMWKMF4XTVW` |
| **Stellar.expert** | https://stellar.expert/explorer/testnet/contract/CBJYV6ITTPW2ZOZ67PJ23LHCO2QM6ER7MPANLRBK2RCB2OMWKMF4XTVW |
| **Stellar Lab** | https://lab.stellar.org/r/testnet/contract/CBJYV6ITTPW2ZOZ67PJ23LHCO2QM6ER7MPANLRBK2RCB2OMWKMF4XTVW |
| **Tx de despliegue** | https://stellar.expert/explorer/testnet/tx/71561b9ea51c90dc4639e8c409495261f946653c01c338d4937c45914ee9eee4 |

## Cómo se juega

1. Conecta **Freighter** (red Testnet) o usa la **billetera de prueba**, que se crea en tu navegador y se fondea sola con Friendbot.
2. Elige una cara del dado (1 a 6) y pulsa **Tirar**.
3. El contrato tira el dado con el PRNG de Soroban. Si aciertas, tu **racha caliente** sube y ganas `10 × racha` puntos (tope 5×).
4. Si fallas, la racha vuelve a 0. Si dejas de jugar ~1 hora, la racha **se apaga sola**.
5. Los 5 jugadores con más puntos entran al **Salón de la Fama**, guardado on-chain.

## Contrato (`contracts/arcade_dice`)

| Función | Qué hace |
| :-- | :-- |
| `play(player, guess)` | Requiere firma del jugador. Valida `1..=6`, tira el dado, actualiza racha, historial, salón de la fama y contadores. |
| `get_stats(player)` | Historial persistente: partidas, aciertos, mejor racha, puntos. |
| `get_streak(player)` | Racha viva y ledger en que expira (0 si ya expiró). |
| `leaderboard()` | Top 5 ordenado por puntos. |
| `global_stats()` | Partidas y aciertos totales. |
| `keep_alive(player)` | Cualquiera puede extender el TTL del historial y del salón de la fama. |

Las reglas viven completamente en el contrato (rango de apuesta, resultado, puntos, orden del top 5); el frontend solo firma y muestra.

## Cómo usé el TTL y por qué

Soroban cobra renta por guardar datos y los borra (o archiva) cuando el TTL llega a 0. Decidí qué dato necesita vivir cuánto según su valor para el juego:

| Dato | Storage | TTL | Por qué |
| :-- | :-- | :-- | :-- |
| `Streak(player)` | **Temporary** | 720 ledgers (~1 h), se reinicia en cada jugada | La racha caliente es parte de la mecánica: si no juegas, debe desaparecer. Con storage temporal el contrato no necesita código de limpieza, y no pagas renta por algo que no te importa guardar. |
| `Stats(player)` | **Persistent** | 30 días; se renueva a 30 días en cada `play` (si bajó de 29) | Es tu historial: no debe perderse por unas semanas de inactividad, pero tampoco hace falta eternamente. |
| `Board` (top 5) | **Persistent** | 30 días, se renueva en cada `play` | Es el dato compartido más importante; cualquier partida lo mantiene vivo. |
| `Games` / `Wins` | **Instance** | 30 días, se renueva en cada `play` | Contadores globales; viven con la instancia del contrato. |

Además `keep_alive` permite que cualquiera (el jugador, un amigo, un bot) pague por extender el historial y el salón de la fama antes de que expiren. Los tests verifican: la racha temporal desaparece tras el TTL mientras el historial persiste, jugar tras expirar reinicia la racha en 1, y tanto `play` como `keep_alive` suben el TTL persistente (`get_ttl`).

## Estructura

```
contracts/arcade_dice/   contrato Soroban (Rust) + 11 tests
web/                     frontend React + TypeScript + Vite (Freighter + billetera de prueba)
docs/                    build publicado con GitHub Pages (rama main)
scripts/deploy.sh        compila y despliega a Testnet
```

## Correr localmente

```bash
# Contrato
cargo test
stellar contract build
./scripts/deploy.sh <tu-identidad-stellar>

# Frontend
cd web && npm install && npm run dev
# build para Pages: npm run build   (salida en ../docs)
```

Si despliegas tu propia instancia, cambia `CONTRACT_ID` en `web/src/config.ts`.

## Limitaciones conocidas

- El PRNG de Soroban es adecuado para un minijuego, pero no para apuestas con dinero: un jugador podría simular la transacción y solo enviarla cuando el resultado le favorezca. Para algo con premios reales habría que usar commit-reveal o un oráculo de aleatoriedad.
- La billetera de prueba guarda su llave en `localStorage` del navegador: solo sirve en Testnet.

## Créditos

Hecho por [@JohannFonseca](https://github.com/JohannFonseca) para el Pura Vida Bootcamp (Oppia Climb · Stellar).
