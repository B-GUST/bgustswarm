# `bgustswarm` — Microservicio de Enjambres Metacognitivos & Servidor MCP

**Part of the B-GUST Ecosystem — bgustops.com · services@bgustops.com**

---

## 1. 🎯 Propósito & Concepción
`bgustswarm` operacionaliza la metacognición humana y la clonación de patrones heurísticos en un DAG de 4 agentes especializados (Analista, Estratega, Creador, Crítico).

---

## 2. ⚡ ¿Qué hace?
- **Autopsia Cognitiva de 5 Dimensiones**: Modela triage, hipótesis, riesgos, priorización y sintaxis.
- **Bucle de Reflexión del Crítico**: Reevalúa respuestas hasta alcanzar un score >= 0.92.
- **Servidor MCP Nativo**: Registra 5 herramientas MCP para integración fluida con `aiyoucli`.

---

## 3. 🛑 Alcance & Límites
- **Qué hace**: Compilar System Prompts rígidos y calibrar heurísticas.
- **Qué NO hace**: No reemplaza la inferencia directa de modelos locales.

---

## 4. 💡 Casos de Uso
- Inyección de heurísticas metacognitivas en agentes de software.
- Ejecución de calibración shadow-run contra respuestas humanas.

---

## 5. 🛠️ Arquitectura & Dependencias
- **Rust Edition 2021**
- `axum`, `utoipa`, `serde`, `tokio`.

---

## 6. 🔌 Referencia de API & Herramientas MCP
- `POST /v1/swarm/evaluate` (alias retrocompatible: `POST /swarm/run`)
- `bgust_metacognition_profile`
- `bgust_metacognition_triage`
- `bgust_metacognition_compile_prompt`
- `bgust_metacognition_critic_evaluate`
- `bgust_metacognition_shadow_calibrate`

### 6.1 ⚙️ Configuración por variables de entorno
| Variable | Default | Descripción |
|----------|---------|-------------|
| `BGUST_INFER_URL` | `http://127.0.0.1:8000` | Backend OpenAI-compatible (`POST /v1/chat/completions`) |
| `BGUST_SWARM_MODEL` | `bgust-default` | Modelo solicitado al backend de inferencia |
| `BGUST_SWARM_MAX_ITERATIONS` | `3` | Rondas máximas del bucle Crítico→Creador |
| `BGUST_SWARM_HOST` | `127.0.0.1` | Interfaz de escucha del servicio |
| `BGUST_SWARM_PORT` | `5006` | Puerto preferido del servicio |
| `BGUST_SERVICE_TOKEN` | — | Bearer token opcional hacia el backend de inferencia |

Rutas públicas: `/health`, `/docs`, `/api-docs/openapi.json`.
Rutas protegidas (token de servicio): `/profiles/default`, `/swarm/run`, `/v1/swarm/evaluate`, `/mcp`.
Si el backend de inferencia falla, `/v1/swarm/evaluate` responde `502 Bad Gateway` (nunca `200` con éxito simulado).

---

## 7. 🏆 Estado & Diferenciación de Mercado
- **Estado**: Producción (v0.1.0) en puerto `5006` y stdio `--mcp-stdio`.
- **Diferenciación**: Único motor de clonación heurística metacognitiva con servidor MCP nativo.
