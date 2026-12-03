# Pura Vida Arcade: Escalada al Chirripó

Minijuego **push-your-luck** (arriesgar o cobrar) construido 100% on-chain en **Stellar Testnet** para el **Campamento 03** del Pura Vida Bootcamp (Oppia Climb).

Escala los **campamentos reales del Pura Vida Bootcamp** desde San Gerardo de Rivas (1 350 m) hasta la Cumbre del Chirripó (3 821 m). En cada paso decides si ir por el **sendero seguro**, arriesgar con un **atajo por la cresta**, o **cobrar y bajar** antes de caer — o antes de que caiga la noche (TTL temporal).

| | |
| :-- | :-- |
| **Juego en vivo** | https://johannfonseca.github.io/pura-vida-arcade/ |
| **Contrato (Testnet)** | `CCJDLZLNVGT6DB7JETKLDPODFRFRR2BEGEQXCI3KA7NHVLX5ZK4FKAB7` |
| **Stellar.expert** | https://stellar.expert/explorer/testnet/contract/CCJDLZLNVGT6DB7JETKLDPODFRFRR2BEGEQXCI3KA7NHVLX5ZK4FKAB7 |
| **Stellar Lab** | https://lab.stellar.org/r/testnet/contract/CCJDLZLNVGT6DB7JETKLDPODFRFRR2BEGEQXCI3KA7NHVLX5ZK4FKAB7 |
| **Tx de despliegue** | https://stellar.expert/explorer/testnet/tx/f0a4eab43e774b01c3f253875ce0e6086aa48f7d58f3f4c64c48205ca53c5982 |

---

## Cómo se juega

1. **Conecta tu billetera:** usa **Freighter** (en red Testnet) o pulsa **Billetera de prueba**, que crea una cuenta en tu navegador y la fondea automáticamente con Friendbot en segundos.
2. **Elige tu ruta en cada campamento:**
   - **Sendero seguro:** `75 %` de éxito → avanzas **+1 campamento**.
   - **Atajo por la cresta:** `45 %` de éxito → saltas **+2 campamentos**.
3. **Arriesga o cobra:**
   - Cada campamento vale `1 punto por cada 10 m` subidos sobre San Gerardo de Rivas (1 350 m).
   - Puedes pulsar **Cobrar y bajar** en cualquier campamento para guardar esos puntos en tu historial y entrar al **Salón de la Fama**.
   - Si fallas una tirada, **caes** y pierdes los puntos acumulados en esa expedición.
   - Si coronas la **Cumbre del Chirripó (3 821 m)**, cobras automáticamente **247 pts + 100 pts de bono de cumbre (347 pts)**.
4. **Cuidado con la noche:** tu expedición activa vive en **storage temporal (~1 hora)**. Si te detienes demasiado tiempo sin dar otro paso ni cobrar, cae la noche y la expedición desaparece sola.

### Los campamentos en el contrato

| # | Campamento | Altitud | Puntos al cobrar |
| :-: | :-- | --: | --: |
| 0 | San Gerardo de Rivas (Base) | 1 350 m | 0 pts |
| 1 | Llano Bonito (Campamento 01) | 2 500 m | 115 pts |
| 2 | Monte Sin Fe (Campamento 02) | 3 000 m | 165 pts |
| 3 | Cuesta de los Arrepentidos (Campamento 03) | 3 300 m | 195 pts |
| 4 | Base Crestones (Campamento 04) | 3 400 m | 205 pts |
| 5 | Valle de los Conejos (Campamento 05) | 3 500 m | 215 pts |
| 6 | Cumbre del Chirripó (Cumbre) | 3 821 m | 247 + 100 bono = **347 pts** |

---

## Contrato inteligente (`contracts/arcade_dice`)

Todas las reglas del juego, el PRNG, las probabilidades, el cálculo de puntos, el orden del top 5 y la expiración de expediciones viven en el contrato Soroban en Rust (`15/15` tests unitarios pasando):

| Función | Descripción |
| :-- | :-- |
| `climb(player, route)` | Requiere `player.require_auth()`. Valida la ruta (`0` sendero / `1` atajo), tira `0..99` con el PRNG de Soroban, actualiza expedición o registra caída / cumbre automática, actualiza historial, top 5 y contadores globales. |
| `cash_out(player)` | Requiere `player.require_auth()`. Verifica que exista una expedición viva en storage temporal, acredita los puntos en el historial persistente, actualiza el Salón de la Fama y cierra la expedición. |
| `get_expedition(player)` | Devuelve la expedición viva (`camp`, `steps`, `expires_at`). Si ya expiró el TTL, devuelve ceros. |
| `get_stats(player)` | Historial persistente del jugador: expediciones, cumbres, caídas, mejor campamento y puntos totales. |
| `leaderboard()` | Top 5 global ordenado de mayor a menor sin duplicados. |
| `global_stats()` | Contadores globales de la instancia: `(pasos, caídas, cumbres)`. |
| `keep_alive(player)` | Función pública para renovar explícitamente el TTL del historial del jugador, del Salón de la Fama y de la instancia del contrato. |
| `version()` | Devuelve `2`. |

---

## Cómo usé el TTL y por qué

En Soroban, el almacenamiento tiene costo de renta y cada entrada expira cuando su TTL (medido en ledgers de ~5 segundos) llega a 0. En lugar de guardar todo en un solo tipo de storage, **cada dato usa el tipo de almacenamiento que coincide con su rol en la mecánica del juego**:

| Dato | Storage | TTL configurado | Por qué esta decisión |
| :-- | :-- | :-- | :-- |
| `Expedition(player)` | **Temporary** | `720` ledgers (~1 hora), renovado en cada `climb` | **El TTL ES parte de las reglas del juego ("cae la noche").** Si el jugador abandona una expedición a mitad de camino, no hace falta pagar renta permanente ni escribir lógica de limpieza: Soroban borra la entrada automáticamente al expirar. |
| `Stats(player)` | **Persistent** | `30 días` (`518 400` ledgers); se extiende cuando baja de `29 días` | Es el récord histórico del jugador (cumbres, caídas, puntos). Debe sobrevivir semanas de inactividad, pero usando `extend_ttl` con umbral (`threshold`) evitamos pagar extensión redundante si ya está fresco. |
| `Board` (Salón de la Fama) | **Persistent** | `30 días`, renovado en cada cobro o cumbre | Es el estado compartido más valioso del arcade; cada jugador que puntúa lo mantiene vivo automáticamente. |
| `Climbs` / `Falls` / `Summits` | **Instance** | `30 días`, renovado en cada `climb` / `cash_out` / `keep_alive` | Son contadores globales pequeños ligados al ciclo de vida del propio contrato. |

Adicionalmente:
- **`keep_alive(player)`** permite desde el frontend (o desde un tercero/bot) pagar la extensión de `+30 días` del historial y del Salón de la Fama antes de que se archiven.
- **Pruebas unitarias de TTL:** `contracts/arcade_dice/src/test.rs` verifica con el ledger simulado de Soroban que (1) al avanzar `EXPEDITION_TTL + 5` ledgers la expedición temporal desaparece y `cash_out` falla con `NothingToCashOut` mientras `Stats` persistente sigue intacto, (2) volver a escalar después de la noche abre una nueva expedición, y (3) `get_ttl` confirma que tanto `climb` como `keep_alive` extienden el TTL persistente.

---

## Estructura del proyecto

```
contracts/arcade_dice/   Contrato Soroban en Rust + 15 tests unitarios
web/                     Frontend React + TypeScript + Vite (Freighter + billetera de prueba + SFX)
docs/                    Build de producción publicado en GitHub Pages desde main
scripts/deploy.sh        Script reproducible de compilación y despliegue a Testnet
```

## Correr localmente

```bash
# 1. Contrato y tests
cargo test
stellar contract build
./scripts/deploy.sh <tu-identidad-stellar>

# 2. Frontend
cd web
npm install
npm run dev
# Build para GitHub Pages (salida en ../docs):
npm run build
```

Si despliegas tu propia instancia, actualiza `CONTRACT_ID` en `web/src/config.ts`.

## Nota de seguridad (PRNG)

El PRNG de Soroban (`env.prng()`) es ideal para un minijuego arcade en Testnet sin dinero real, pero en una aplicación con apuestas de valor real un usuario avanzado podría simular la transacción antes de enviarla. Para apuestas con fondos reales se implementaría un esquema *commit-reveal* o un oráculo VRF.

## Créditos

Creado por [@JohannFonseca](https://github.com/JohannFonseca) para el **Pura Vida Bootcamp** (Oppia Climb · Stellar).
