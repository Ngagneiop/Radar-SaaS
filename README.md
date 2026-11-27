# NicheRadar — Plateforme SaaS B2B d'Intelligence de Niches

**NicheRadar** détecte, analyse et classe les niches micro-SaaS et SaaS B2B en 3 catégories (**🚀 Va cartonner / Breakout**, **📈 En tendance / Trending**, **📉 Flop / Saturé / Declining**), avec recalcul dynamique sur **90J / 180J / 365J**, barème de pricing stratégique, Top 5 des zones géographiques rentables et export **Étude de marché PDF A4 en Rust pur**.

---

## Architecture & Durcissement Sécurité

### Backend Rust (`/backend` — `axum` + `sqlx`)
- **Sûreté mémoire & analyse statique :** `#![forbid(unsafe_code)]`, `[lints.clippy]` (`all = "deny"`, `pedantic = "warn"`, `unwrap_used = "deny"`, `expect_used = "deny"`, `dbg_macro = "deny"`, `todo = "deny"`), `deny.toml` et workflow CI `.github/workflows/security.yml`.
- **Middlewares HTTP (`tower-http`) :** `CatchPanicLayer` personnalisé (JSON `500` générique sans stacktrace), `DefaultBodyLimit` (`64 KB`), `TimeoutLayer`, CORS restrictif basé sur `FRONTEND_URL`, et en-têtes de sécurité (`X-Content-Type-Options: nosniff`, `X-Frame-Options: DENY`, `Content-Security-Policy`, `Referrer-Policy: no-referrer`, `Strict-Transport-Security`).
- **Secrets & Configuration :** `AppConfig` validé *fail-fast* au démarrage, `secrecy::SecretString` sur tous les secrets (`DATABASE_URL`, `JWT_SECRET`, clés API).
- **Auth, RBAC & Anti-IDOR :** Hachage `argon2`, JWT HS256 + cookie `HttpOnly; SameSite=Strict; Secure`, isolation stricte par organisation (`OrgId`) sur toutes les routes, DTOs avec `#[serde(deny_unknown_fields)]` et `validator`.
- **Rate Limiting granulaire :** Token-bucket par sensibilité (`Auth`: 5 req/min/IP, `PDF`: 10 req/min, `API`: 120 req/min) avec extraction IP via `TRUSTED_PROXIES`, réponses `429` + `Retry-After`.
- **Génération PDF isolée (`printpdf`) :** Endpoint `GET /api/v1/niches/{id}/report.pdf` en Rust pur (sans navigateur headless ni shell externe), assainissement des textes, plafond de taille (`MAX_PDF_BYTES`) et timeout dédié.

### Frontend Next.js (`/frontend`)
- **Next.js App Router**, **TypeScript (`strict: true`)**, **Tailwind CSS**, **Lucide Icons**, **Recharts**.
- Dark mode natif avec toggle clair/sombre, sélecteur global persistant `90 Jours | 180 Jours | 365 Jours`, filtres par statut, graphiques interactifs et téléchargement PDF.

---

## Démarrage rapide

### Option A — Google AI Studio Build (Autonome à la racine)
Le dépôt est directement compatible **Google AI Studio Build** (`metadata.json`, `vite.config.ts`, `index.html`, `src/`) :
- Importez le dépôt GitHub dans **Google AI Studio** : l'application démarre immédiatement avec les 12 niches, le moteur de scoring `90J / 180J / 365J`, les graphiques Recharts, l'export PDF A4 (`jsPDF`) et le bouton **« Analyser avec Gemini »** (`@google/genai`, clé `GEMINI_API_KEY` injectée automatiquement par AI Studio).
- En local : `npm install && npm run dev` (port `3000`).

### Option B — Full-Stack Production (Backend Rust + Frontend Next.js)
#### 1. Backend Rust (mode démo immédiat sans PostgreSQL ou avec PostgreSQL)
```bash
cp .env.example backend/.env
# Mode démo rapide en mémoire (12 niches pré-chargées) :
# USE_IN_MEMORY_STORE=true
cd backend
cargo run
```
Compte démo pré-chargé : `demo@nicheradar.io` / `NicheRadar2026!`

### 2. Frontend Next.js
```bash
cd frontend
npm install
npm run dev
```
Ouvrir `http://localhost:3000`.

### 3. Vérification & Tests Sécurité
```bash
cd backend
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test --all-targets
```
