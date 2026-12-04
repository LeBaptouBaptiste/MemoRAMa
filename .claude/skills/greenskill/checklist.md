# Checklist GreenSkill

Chaque entrée : **motif** (regex pour l'outil Grep, avec le dossier où chercher), **coût** (pourquoi ça consomme),
**correctif** type. Les exemples sains du projet servent de modèle.

## Front : rendu et animation (`frontend/src`)

- **F1. Boucle de rendu permanente.** Motif : `requestAnimationFrame|setAnimationLoop`. Coût : le GPU calcule 60
  images par seconde même quand rien ne bouge. Correctif : rendu à la demande, une boucle seulement pendant une
  animation, qui s'arrête seule. Modèle : `loop` et `requestRender` dans `lib/components/RamScene.svelte`.
- **F2. Timer qui réveille le CPU.** Motif : `setInterval|setTimeout\(`. Coût : un réveil à chaque tick, onglet caché
  compris. Correctif : réagir à un évènement plutôt que sonder ; `clearInterval` dans le nettoyage de `$effect` ou
  `onMount` ; suspendre quand `document.hidden`.
- **F3. Animation CSS infinie.** Motif : `animation[^;]*infinite`. Coût : le compositeur repeint en continu.
  Correctif : animation finie ou déclenchée par une action, et `@media (prefers-reduced-motion: reduce)`.
- **F4. Mouvement imposé.** Motif : `prefers-reduced-motion` absent d'un fichier qui anime. Coût : animations
  calculées pour qui les a refusées. Correctif : couper l'animation (modèle : `use3d` dans `Museum.svelte`).
- **F5. Anticrénelage inutile.** Motif : `antialias:\s*true` dans un fichier qui utilise `EffectComposer`. Coût :
  tampon multi-échantillonné de la taille du canvas, alloué et résolu à chaque image, alors que le composer rend
  la scène dans ses propres cibles (l'anticrénelage du canvas ne s'applique qu'au dernier quadrilatère plein écran).
  Correctif : `antialias: false` ; si l'anticrénelage est voulu, `samples` sur la cible du composer.
- **F6. GPU dédié réveillé.** Motif : `powerPreference:\s*'high-performance'`. Coût : sur un portable à deux GPU, le
  GPU dédié reste allumé tant que la page est ouverte. Correctif : `'low-power'` pour une scène légère rendue à la
  demande.
- **F7. Pixels en trop.** Motif : `devicePixelRatio` sans `Math.min`. Coût : 9 fois plus de pixels sur un écran
  à densité 3. Correctif : plafonner à 2 (modèle : `MAX_PIXEL_RATIO`).
- **F8. Reflow forcé.** Motif : `getBoundingClientRect|offsetWidth|offsetHeight` dans une fonction appelée à chaque
  image. Correctif : mesurer au redimensionnement (`ResizeObserver`), pas à chaque image.

## Front : chargement (`frontend/src`, `frontend/static`, `frontend/build`)

- **C1. Gros module chargé d'office.** Motif : `^import .* from 'three'` dans un composant de page. Coût : le
  navigateur télécharge et analyse three.js même sans 3D. Correctif : `import()` dynamique au moment où la scène
  démarre (modèle : `start()` dans `RamScene.svelte`).
- **C2. Polices lourdes.** Motif (Glob) : `**/*.{ttf,otf}`. Correctif : woff2, sous-ensemble latin.
- **C3. Images lourdes.** Glob sur `frontend/static/**` puis taille des fichiers : au-delà de 100 Ko, passer en
  AVIF ou WebP aux dimensions affichées.
- **C4. Texte non compressé.** Vérifier `content-encoding: gzip` sur le JS
  (`curl -sI -H 'Accept-Encoding: gzip' <site>/_app/...js`). Correctif : `npm run compress` (déjà dans le
  `Containerfile`) et service des `.gz` par `static_files.rs`.
- **C5. Cache.** Motif : `Cache-Control|CACHE_CONTROL` dans `backend/src/static_files.rs` : les fichiers
  `_app/immutable/` doivent être `immutable` un an, sinon le navigateur les redemande.
- **C6. Requêtes répétées.** Motif : `fetch\(` hors de `lib/api.ts`, ou un appel de `lib/api.ts` dans un `$effect`.
  Coût : un aller-retour réseau à chaque changement d'état. Correctif : un appel au montage, puis mise à jour locale.

## Back : Rust / Axum (`backend/src`)

- **B1. Blocage du runtime.** Motif : `std::thread::sleep|std::fs::|read_to_string\(` dans une `async fn`. Coût :
  un thread du runtime immobilisé, d'autres créés. Correctif : `tokio::task::spawn_blocking` (modèle : `hash` dans
  `accounts.rs`).
- **B2. Sondage actif.** Motif : `loop \{` suivi de `sleep\(` court, `from_millis\(`. Correctif : notification
  (`tokio::sync::Notify`, canal) ou intervalle long et justifié.
- **B3. Réponses indentées.** Motif : `to_string_pretty|to_vec_pretty`. Coût : 20 à 30 % d'octets en plus à chaque
  réponse, et autant de tokens à lire pour une IA. Correctif : `serde_json::to_string`.
- **B4. Copies inutiles.** Motif : `\.clone\(\)` d'une collection entière sous un verrou ou dans une boucle.
  Correctif : ne copier que ce qui sort du verrou.
- **B5. N+1.** Motif : `store\.(read|update)` dans une boucle `for`. Correctif : une seule transaction.
- **B6. Timers de fond.** Motif : `interval\(|Duration::from_secs\(`. Vérifier que la période correspond au besoin
  (modèle : balayage des TTL toutes les 60 s, pour une TTL d'une heure au minimum).

## IA : serveur MCP (`backend/src/mcp.rs`)

- **M1. Sorties verbeuses.** Voir B3 : chaque espace d'indentation est un token que le modèle lit, à chaque appel.
  Mesure :
  ```sh
  curl -s localhost:18080/mcp -H 'Content-Type: application/json' \
    -H 'Accept: application/json, text/event-stream' -H 'MCP-Protocol-Version: 2025-06-18' \
    -d '{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"list_cells","arguments":{}}}' | wc -c
  ```
- **M2. Collections sans filtre.** Un outil qui ne sait que tout renvoyer pousse l'IA à tout lire. Correctif :
  filtres et recherche (modèle : `ListFilter`, `search_cells`).
- **M3. Descriptions longues.** `INSTRUCTIONS` et les `description` d'outils partent à chaque session : courtes et
  factuelles.

## Conteneur et CI (`Containerfile`, `backend/Cargo.toml`, `.github/workflows`)

- **K1. Image.** Motif : `^FROM` dans le `Containerfile` : l'image finale doit être `scratch` avec le binaire seul.
  Budget vérifié par `scripts/offline-test.sh`.
- **K2. Binaire.** Motif : `opt-level|lto|codegen-units|strip|panic` dans `[profile.release]`.
- **K3. Exécutions remplacées.** Motif : `concurrency` absent d'un workflow déclenché par `pull_request`. Correctif :
  `cancel-in-progress` sur les PR, jamais sur un déploiement.
- **K4. Travail en double.** Motif : `docker build|offline-test.sh|cargo test` dans plusieurs jobs d'une même PR.
  Correctif : mutualiser, ou cache de build (`cache-from`).
- **K5. Filtres de chemins.** `paths-ignore` évite de tout reconstruire pour une PR de documentation, mais un check
  requis qui ne tourne pas reste en attente et bloque le merge : seulement sur des jobs non requis.
