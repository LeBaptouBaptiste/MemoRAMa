# Contexte de build : racine du depot. Images epinglees par digest (index multi-arch),
# tag exact en commentaire ; digest seul : podman/buildah refusent tag + digest ensemble.

# docker.io/library/node:24.22.3-alpine3.24
FROM docker.io/library/node@sha256:116b800c3754b440ee0aa3ed2f20f5bf3d99a554bfd9adeea09ea8017f6e85f5 AS front
WORKDIR /src/frontend
COPY frontend/package.json frontend/package-lock.json frontend/.npmrc ./
RUN npm ci --ignore-scripts
COPY frontend/ ./
RUN npm run check && npm test && npm run build && npm run compress

# docker.io/library/rust:1.100.1-alpine3.24 (cible musl : binaire statique)
FROM docker.io/library/rust@sha256:18f976945a72e7862f00f6aa3b3c96e4abb0db4316dbb098498b0eb1b936c915 AS back
# cargo-auditable embarque la liste des crates dans le binaire : Trivy en tire le SBOM et les CVE
# (sans elle, une image scratch n'expose aucun composant)
RUN cargo install cargo-auditable --version 0.7.8 --locked
WORKDIR /src/backend
# Dependances compilees dans une couche a part, reutilisee tant que Cargo.lock ne bouge pas
COPY backend/Cargo.toml backend/Cargo.lock ./
RUN mkdir src && echo 'fn main() {}' > src/main.rs && touch src/lib.rs \
    && cargo auditable build --release --locked && rm -rf src
COPY backend/ ./
COPY --from=front /src/frontend/build /src/frontend/build
RUN touch src/main.rs src/lib.rs && cargo test --release --locked && cargo auditable build --release --locked \
    && mkdir -p /out/data && cp target/release/memorama /out/memorama

# Image finale : le binaire seul (defi dRAMe). Ni shell, ni libc, ni gestionnaire de paquets.
FROM scratch
# Le binaire appartient a root et n'est pas modifiable par le processus qui l'execute
COPY --from=back --chown=0:0 --chmod=0555 /out/memorama /memorama
COPY --from=back --chown=65534:65534 /out/data /data
COPY LICENSE /licenses/LICENSE
USER 65534:65534
ENV PORT=8080 DATA_DIR=/data
EXPOSE 8080
HEALTHCHECK --interval=30s --timeout=5s --start-period=5s --retries=3 CMD ["/memorama", "healthcheck"]

ARG VERSION=dev
ARG COMMIT=none
ARG CREATED=unknown
LABEL org.opencontainers.image.title="MemoRAMa" \
      org.opencontainers.image.description="Le musee des reussites de l'Humanite, range dans une barrette de RAM" \
      org.opencontainers.image.source="https://github.com/LeBaptouBaptiste/MemoRAMa" \
      org.opencontainers.image.licenses="AGPL-3.0-only" \
      org.opencontainers.image.version="${VERSION}" \
      org.opencontainers.image.revision="${COMMIT}" \
      org.opencontainers.image.created="${CREATED}" \
      org.opencontainers.image.base.name="scratch"

ENTRYPOINT ["/memorama"]
