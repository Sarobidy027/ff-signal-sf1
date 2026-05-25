# ============================================================
# ff-signal-sf1 — Dockerfile
# Image Node.js 20 + Rust builder pour le module natif
# ============================================================

# --- Stage 1: Build Rust native module ---
FROM rust:1.76-slim-bookworm AS rust-builder

WORKDIR /app/native

# Installer dépendances système pour la compilation Rust
RUN apt-get update && apt-get install -y --no-install-recommends \
pkg-config \
libssl-dev \
&& rm -rf /var/lib/apt/lists/*

# Copier les fichiers Rust
COPY native/Cargo.toml native/build.rs ./
COPY native/src ./src/

# Compiler le module natif en release
RUN cargo build --release

# --- Stage 2: Build TypeScript ---
FROM node:20-slim AS ts-builder

WORKDIR /app

# Copier les fichiers de dépendances
COPY package.json package-lock.json ./
RUN npm ci --production=false

# Copier le code source TypeScript
COPY tsconfig.json ./
COPY src/ ./src/
COPY shared/ ./shared/

# Copier le module natif compilé
COPY --from=rust-builder /app/native/target/release/libff_signal_sf1.so ./native/
COPY native/index.js ./native/

# Compiler TypeScript
RUN npm run build:ts

# --- Stage 3: Production ---
FROM node:20-slim

WORKDIR /app

# Installer les dépendances runtime uniquement
RUN apt-get update && apt-get install -y --no-install-recommends \
ca-certificates \
&& rm -rf /var/lib/apt/lists/*

# Créer un utilisateur non-root
RUN useradd --create-home --shell /bin/bash appuser

# Copier les dépendances de production
COPY package.json package-lock.json ./
RUN npm ci --production

# Copier les fichiers buildés
COPY --from=ts-builder /app/dist ./dist
COPY --from=ts-builder /app/native ./native
COPY --from=ts-builder /app/shared ./shared

# Copier les fichiers de configuration
COPY .env.example ./.env.example

# Changer les permissions
RUN chown -R appuser:appuser /app

# Utiliser l'utilisateur non-root
USER appuser

# Exposer le port
EXPOSE 3000

# Health check
HEALTHCHECK --interval=30s --timeout=5s --start-period=10s --retries=3 \
CMD node -e "require('http').get('http://localhost:3000/health', (r) => { process.exit(r.statusCode === 200 ? 0 : 1); })"

# Démarrer l'application
CMD ["node", "dist/main.js"]