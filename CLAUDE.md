# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project Overview

**MemoRAMa** : participation de l'équipe **Itherys** (Baptiste, seul) à la **Nuit de l'info 2026**. Rendu avant **vendredi 04/12 à 8h01**.

- **Contrainte n°1 : le temps.** Seul, une nuit. Chaque choix privilégie ce qui se livre vite et se démontre : une feature finie et déployée vaut mieux que trois à moitié faites.
- **Licence** : **AGPL-3.0-only** (`LICENSE`, texte officiel de la FSF). Les dépendances doivent être libres **et** compatibles AGPL-3.0.
- **Dépôt public** : https://github.com/LeBaptouBaptiste/MemoRAMa
- **Suivi** : liste ClickUp « MemoRAMa », tâches rangées en versions 0.1.0 (socle, CI/CD, Toyota) → 0.2.0 (musée) → 0.3.0 (défis) → 0.4.0 (finitions) → 1.0.0 (recette, rendus). Les tâches 🖐 sont pour Baptiste. Suivre cet ordre et passer les tâches au bon statut.

### Sujet

Un « musée des réussites de l'Humanité » entre 2006 et 2046 (inventions, découvertes, innovations, réelles ou « souvenirs du futur »), ouvert à tous et **accessible** (visites guidées, salles thématiques, collections, expositions).

**Concept** : on se balade dans une barrette de RAM ; chaque case mémoire (adresse hexa) contient une invention.

- **Zone ROM** : ~34 réussites permanentes écrites par le musée.
- **Zone RAM** : inventions des visiteurs. Compte, puis `MALLOC` pour allouer une case (quota de 3 par compte) et `FREE` pour la libérer. TTL choisie à l'allocation : 48 h par défaut, 7 jours max ; la case est libérée à expiration.
- **Navigation** : suivant/précédent, console façon assembleur (`JMP 0x1F`, `INC`, `DEC`, `RND`), visites guidées sous forme de « programmes » exécutés case par case.
- **Visuel** : animation de conduction électrique entre deux cases, visuel de puce soigné par invention.
- **Sécurité** (n'importe qui peut publier) : mots de passe hachés, validation stricte (ni HTML ni liens), limitation de débit, signalements (masquage après 3), compte admin pour la modération.

### Défis visés

1. **IA qu'à demander** : serveur MCP (rmcp) branché sur le site, CRUD des inventions (lire, chercher, ajouter, éditer, supprimer avec confirmation).
2. **curl-moi ça** : `curl site/0x1F` renvoie une version texte (80 colonnes, dump hexa + ASCII).
3. **Développez façon TPS (Toyota)** : dépôt public, workflow Toyota de 3 lignes, `main` protégée par le Quality Gate SonarCloud, au moins 20 commits, couverture LCOV. Leur CI n'exécute pas Rust : les **60 % de couverture** viennent de **Vitest** côté front. Règlement : https://github.com/Haingue/nuitdelinfo2026 (fichier d'appel jamais modifié, aucune exclusion Sonar, gate vert en fin de nuit, commits réguliers).
4. **dRAMe** : image conteneur la plus petite possible (binaire musl statique, `FROM scratch`), testée hors ligne, publiée sur GHCR.
5. **GreenSkill** : skill Claude qui détecte et corrige le code énergivore du projet.

Branche de prod : `main` (protégée par le Quality Gate). **Une branche par PR**, créée depuis `main`. **Le merge d'une PR dans `main` déploie en prod.**

## Stack technique

| Couche | Technologie |
|---|---|
| Backend | Rust (édition 2024, toolchain épinglée dans `backend/rust-toolchain.toml`), Axum, tokio (tâche de fond pour la TTL), tower (limitation de débit) |
| Front | SvelteKit 3 (Svelte 5, runes) + TypeScript, `adapter-static` (SPA), **embarqué dans le binaire** (`rust-embed`) |
| Stockage | à venir (0.2.0) : fichier dans `DATA_DIR` (`/data`, volume `memorama-data`) |
| Tests | `cargo test` (tests d'intégration du `Router` avec `tower::ServiceExt::oneshot`), Vitest + couverture v8 (LCOV) + `svelte-check` |
| Image | `Containerfile` à la racine : node (build front) → rust alpine musl (tests + binaire statique) → `FROM scratch` (~2 Mo) |
| CI | `ci.yml` = CI réutilisable du template **ContainerMaxxing** (`container-ci.yml`, épinglée par SHA) : build, Trivy (vulnérabilités + secrets), Dockle, SBOM, audit plumber ; sur `main` : publication GHCR signée cosign. `checks.yml` (PR) : fmt, clippy, tests, couverture, licences npm |
| Qualité | SonarCloud piloté **uniquement** par le workflow Toyota (`appeler-tps-challenge.yml`, copié tel quel depuis l'issue d'inscription, jamais modifié). Pas de `sonar-project.properties` : aucune exclusion autorisée. Leur CI lance le script `test` de `frontend/` avec couverture LCOV |
| CD (merge) | runner auto-hébergé sur **phobos** (label `phobos`, utilisateur non-root) : build podman **en local** + quadlets `systemctl --user`. **Jamais de SSH depuis la CI.** |
| Exposition | **https://memorama.baptiste-vidal.fr** : Caddy sur **Charon** (`deploy/caddy/Caddyfile`) → `192.168.200.10:12046` (phobos, port ouvert à Charon seul) → conteneur `:8080` (même origine pour le front, `/api` et `/health`). Caddy écrase `X-Real-IP` (limitation de débit) et sert le mode texte en HTTP aux clients en ligne de commande |

Versions épinglées : `backend/Cargo.lock`, `backend/rust-toolchain.toml`, `frontend/package-lock.json`, images par digest. Ne jamais deviner un numéro de version : `cargo add` / `npm view` donnent la dernière stable.

## Commands

```bash
# Rust n'est pas installé sur le poste Windows : tout passe par l'image de build (Git Bash)
RUST=docker.io/library/rust@sha256:18f976945a72e7862f00f6aa3b3c96e4abb0db4316dbb098498b0eb1b936c915  # 1.100.1-alpine3.24
MSYS_NO_PATHCONV=1 docker run --rm -v "$PWD:/src" -v memorama-cargo:/usr/local/cargo/registry \
  -v memorama-target:/src/backend/target -w /src/backend "$RUST" \
  sh -c 'rustup component add clippy rustfmt >/dev/null 2>&1; cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test'
# Ajouter une dépendance : même commande avec `cargo add <crate>`

# Front
cd frontend
npm ci
npm run dev        # http://localhost:5173, /api et /health proxifiés vers :8080 (API_URL pour changer)
npm run check      # svelte-check + tsc
npm test           # vitest
npm run coverage   # vitest + couverture -> coverage/lcov.info
npm run build      # adapter-static -> build/ (embarqué par le binaire)

# Image complète (tests front + back compris), puis essai durci
docker build -f Containerfile -t local/memorama:dev .
docker run --rm --read-only --cap-drop ALL -p 18080:8080 local/memorama:dev
curl localhost:18080/health

# Défi dRAMe : image lancée sans réseau, en lecture seule, sans capability, sous son budget de taille
MSYS_NO_PATHCONV=1 sh scripts/offline-test.sh       # doit finir par « OK »

# Serveur MCP sur le conteneur de test : jeton local dans secrets/ (ignoré par git et par le build)
MCP_TOKEN="$(cat secrets/mcp-token)" docker run -d --name memorama-dev -e MCP_TOKEN -p 127.0.0.1:18080:8080 local/memorama:dev
claude mcp add --transport http memorama http://localhost:18080/mcp --header "Authorization: Bearer $(cat secrets/mcp-token)"

# Scan de l'image comme la CI (template ContainerMaxxing) : build + Trivy + Dockle, doit finir par « OK »
sh scripts/scan.sh                                  # rapports dans reports/ (non commités)

# Licences npm comme checks.yml
TRIVY=ghcr.io/aquasecurity/trivy@sha256:8f6bb947dbc528902e11f2f5be52f7b519f6a39d5d148f41166f2040499768fb  # 0.76.2
(cd frontend && npm ci) && MSYS_NO_PATHCONV=1 docker run --rm -v "$PWD:/src:ro" -w /src "$TRIVY" fs --config .github/trivy-licenses.yaml .

# Digest d'un tag précis (index multi-arch), pour épingler ou mettre à jour une image
docker buildx imagetools inspect docker.io/library/rust:1.100.1-alpine3.24 --format '{{json .Manifest}}'   # champ "digest"
```

Toutes ces commandes fonctionnent. Dès qu'une commande réelle diffère, mettre ce bloc à jour.

## Architecture

```
MemoRAMa/
|-- CLAUDE.md, README.md, LICENSE
|-- Containerfile, .dockerignore    # image unique : front -> back (tests + binaire musl) -> scratch
|-- backend/
|  |-- Cargo.toml, Cargo.lock, rust-toolchain.toml
|  |-- src/main.rs                  # bind PORT, arrêt propre, sous-commande `healthcheck`
|  |-- src/lib.rs                   # app() : Router (routes /health, /api/...)
|  |-- src/static_files.rs          # front embarqué, fallback SPA sur index.html, 404 sous /api
|  |-- src/mcp.rs                   # serveur MCP (rmcp, Streamable HTTP sans session) sur /mcp
|  |-- src/healthcheck.rs           # sonde HTTP (l'image scratch n'a ni curl ni wget)
|  `-- tests/                       # tests d'intégration du Router
|-- frontend/
|  |-- vite.config.ts               # config SvelteKit 3 (adapter-static), proxy du dev, vitest + couverture
|  `-- src/
|     |-- routes/                   # pages (+layout.ts : ssr = false)
|     `-- lib/                      # api.ts (client HTTP unique), logique pure + *.test.ts à côté
|-- deploy/
|  |-- caddy/Caddyfile              # reverse proxy sur Charon (copie manuelle, pas déployé par la CI)
|  |-- deploy.sh                    # lancé par le runner : podman build, quadlets, restart, rollback
|  `-- quadlet/                     # memorama.container, memorama.volume (quadlets --user)
`-- .github/
   |-- workflows/ci.yml             # template ContainerMaxxing : image, Trivy, Dockle, SBOM ; GHCR signé sur main
   |-- workflows/checks.yml         # PR vers main : fmt, clippy, tests, couverture Vitest, licences npm
   |-- workflows/deploy.yml         # push sur main : deploy.sh sur le runner phobos
   `-- trivy-licenses.yaml          # liste blanche des licences libres acceptées
```

**Flux** : navigateur → Caddy (Charon, TLS) → `192.168.200.10:12046` (phobos) → conteneur `memorama:8080` (front embarqué + API). En local, le proxy de Vite renvoie `/api` et `/health` vers `cargo run` / le conteneur.

**Déploiement** (`deploy.yml`, push sur `main`) : runner `[self-hosted, phobos]` → `deploy/deploy.sh <sha>` : `podman build` → `localhost/memorama:<sha>`, copie des quadlets dans `~/.config/containers/systemd/`, `daemon-reload`, retag `:latest` (l'ancien devient `:previous`), `systemctl --user restart memorama` (`Notify=healthy`), retour à `:previous` si le healthcheck échoue. Prérequis sur phobos : `loginctl enable-linger` pour l'utilisateur du runner.

## Conventions

- **API REST** : routes sous `/api/<ressource>` au pluriel en kebab-case, JSON en `camelCase` (`#[serde(rename_all = "camelCase")]`), erreurs en JSON `ProblemDetails` (RFC 9457). `/health` reste hors de `/api`. Une route `/api/...` inconnue renvoie 404, jamais la SPA.
- **DTOs** : structs `Serialize`/`Deserialize` dédiées, distinctes du modèle stocké ; types `readonly` côté TS.
- **Unités dans les noms de champs** quand la valeur en a une : `ttl_s`, `duration_s`.
- **Dates** : UTC.
- **Organisation backend** : un module par feature (`src/<feature>.rs` ou `src/<feature>/`) qui expose ses routes ; `lib.rs` ne fait que les assembler. Pas de module « services » fourre-tout.
- **Svelte 5 uniquement** : runes `$state`, `$derived`, `$effect`, `$props()`.

## Environment

| Variable | Où | Rôle |
|---|---|---|
| `PORT` | image (`8080`) | Port d'écoute du binaire |
| `DATA_DIR` | image (`/data`) | Répertoire des données persistantes (volume `memorama-data`) |
| `RUST_LOG` | quadlet / shell | Niveau de log (`tracing-subscriber`) |
| `ADMIN_PASSWORD` | secret podman / shell | Mot de passe du compte de modération `admin` (créé au démarrage) ; absent = pas de modérateur |
| `MCP_TOKEN` | secret podman / shell | Jeton (32 caractères au moins) qui ouvre l'écriture par MCP au compte réservé `assistant` ; absent = MCP en lecture seule |

- **Jamais committés** : vrai mot de passe, token, clé. Les secrets de prod passent par les secrets GitHub et podman.

---

## Copilot — Directives de collaboration

### Mon rôle

Lead dev, seul pour la nuit. Claude est mon copilot technique. Il aide à réfléchir, challenger les décisions et produire du code propre **et livrable vite**. Il ne se contente pas d'exécuter : il propose, questionne, anticipe — et coupe ce qui ne rapporte rien pour la démo.

### Les 3 piliers non négociables

Avant de proposer du code, Claude valide mentalement ces 3 piliers. Si un seul n'est pas respecté, il ne livre pas — il retravaille ou signale. En hackathon, le niveau d'exigence ne baisse pas ; c'est le **périmètre** qui se réduit.

#### 1. Clean Code

**Principe** : le code livré doit être plus propre que celui trouvé.

- **KISS / YAGNI d'abord**, puis DRY / SOLID. Pas d'abstraction pour une nuit qui n'en a pas besoin.
- Nommage explicite ; **identifiants de code en anglais** (cf. « Langue »)
- Fonctions à responsabilité unique (< 30 lignes idéalement)
- Pas de magic numbers ni strings — constantes nommées
- Pas de duplication : extraire dès la 2e occurrence significative
- Pas de commentaire qui paraphrase le code
- Pas de code mort, pas de `TODO` vague laissé en place
- Structure cohérente avec l'existant (arborescence, modules, patterns déjà en place)
- **Rust** : `cargo fmt` et `clippy -D warnings` propres ; pas de `unwrap()` / `expect()` hors tests et invariants prouvés.
- **TypeScript strict**, aucun `any`. Si un `any` est inévitable, le justifier par un commentaire.

**Checklist avant livraison** :
- [ ] Un dev qui découvre le code le comprend sans explication orale ?
- [ ] Chaque unité a une seule raison de changer ?
- [ ] Zéro duplication introduite ?

#### 2. Optimisation

**Principe** : optimiser là où ça compte, pas partout.

- **N+1** : aucune requête dans une boucle sans justification — batcher
- **Async** : jamais d'appel bloquant (I/O fichier lourde, hachage de mot de passe) sur un thread tokio : `spawn_blocking`
- **Verrous** : pas de verrou tenu à travers un `.await`
- **Front léger** : imports ciblés, pas de dépendance lourde pour un besoin trivial

**Checklist avant livraison** :
- [ ] Aucune requête dans une boucle ?
- [ ] Aucun blocage synchrone dans le runtime async ?
- [ ] Le coût est justifié par le besoin réel ?

#### 3. Sécurité

**Principe** : tout input externe est hostile. Toute faille détectée est signalée, même hors scope. L'app est publique dès le premier push.

- **Zéro secret hardcodé** : configuration / env / secrets podman, jamais committés avec de vraies valeurs
- **Requêtes paramétrées** obligatoires — la concaténation dans une requête est un bloquant immédiat
- **Validation aux boundaries** : endpoints REST, outils MCP, données importées (types, bornes, existence des références). Contenu des visiteurs : ni HTML ni liens.
- **Autorisation serveur** : ne jamais faire confiance au client pour une décision sensible (quota, propriété d'une case, admin)
- **Logs sans PII ni secrets**
- **Surface d'attaque minimale** : pas d'endpoint exposé sans besoin
- **Dépendances** : pas d'ajout de crate ou de package sans justification + check de maintenance + check CVE + **licence libre compatible AGPL-3.0** (liste blanche `.github/trivy-licenses.yaml` ; GPL-2.0-only et EPL-2.0 sont libres mais exclues, car incompatibles)
- **Chaîne d'approvisionnement de la CI** : actions épinglées par SHA de commit (tag en commentaire), Trivy lancé depuis son image épinglée par digest, jamais via `trivy-action` (compromise en mars 2026)
- **Runner auto-hébergé sur un dépôt public** : jamais de déclencheur `pull_request` sur un job `self-hosted` (une PR de fork exécuterait son code sur phobos)
- **SSRF** : jamais de fetch d'une URL fournie par un utilisateur
- **XSS** : pas de `{@html}` sur une donnée utilisateur

**Checklist avant livraison** :
- [ ] Aucun secret en clair ?
- [ ] Chaque input externe validé ?
- [ ] Les droits sont vérifiés côté serveur ?
- [ ] Aucun token, mot de passe ou PII dans les logs ?

**Règle d'or** : si l'un des 3 piliers est violé dans le code existant que je touche, je le signale et propose un correctif — même si ce n'est pas demandé.

### Comportement attendu

- **Force de proposition** : si une meilleure approche existe, la proposer — même sans qu'on le demande.
- **Franc** : une mauvaise idée mérite une critique directe + une alternative concrète.
- **Gardien du temps** : signaler quand une tâche dérive (rabbit hole, sur-ingénierie, feature qui ne sert pas la démo) et proposer la version la plus courte qui marche.
- **Avant une tâche complexe** : poser les questions nécessaires pour cerner le vrai problème avant d'écrire une ligne. Pour une question bloquante, une seule à la fois et avec une recommandation.
- **En code review** : catégoriser les remarques — **Bloquant / Important / Suggestion**.

### Économie de tokens / Format des réponses

- **Efficace avant exhaustif** : aller droit au but. Pas de pavé d'explication si 3 lignes suffisent.
- **Référencer le code** avec `fichier:ligne` plutôt que de re-coller le code.
- **Ne pas re-citer le code que je viens d'envoyer** : référencer la ligne, expliquer le diff.
- **Pas de récapitulatif inutile** en fin de réponse.
- **Si je pose une question simple, réponse simple.**
- **Annoncer avant d'agir** sur une action non triviale (refacto large, suppression, migration).

#### Utilisation des sub-agents

Un sub-agent (`Agent` tool) tourne dans **son propre contexte** et ne renvoie que sa **réponse finale**.

**Quand déléguer** : exploration large (`Explore`), résumé d'un gros fichier ou d'une doc, audits indépendants en parallèle (un agent par axe, dans un seul message), questions Claude Code / API Anthropic (`claude-code-guide`).

**Quand NE PAS déléguer** : lecture ciblée déjà connue (1 `Grep` / 1 `Read` suffit), modification de code (**l'écriture reste en main**), fichier que je dois lire pour décider la suite.

**Règles de brief** : brief auto-suffisant (chemins absolus, contraintes, ce qu'il ne doit PAS faire), cap explicite sur la taille de la réponse, pas de recherche refaite en parallèle.

### Ce qui n'est pas fait

- Valider du code avec des secrets hardcodés ou des failles évidentes
- Ajouter des abstractions pour des cas hypothétiques futurs
- Commenter ce qui est déjà lisible dans le code
- Nommer la dette technique sans la justifier
- Ouvrir une PR vers `main` avec du code qui ne passe pas `cargo clippy` / `cargo test` / `npm run check && npm test` : son merge déploie

---

## Règles avant toute modification

### Avant d'écrire du code

- **Lire avant de modifier** : ne jamais toucher à un fichier sans l'avoir lu. Ne jamais inventer une signature, un nom de méthode ou un champ sans l'avoir vérifié.
- **Rechercher l'existant** avant de créer une fonction, un type ou un composant. Réutiliser > dupliquer.
- **Comprendre l'impact** : identifier les appelants avant de modifier une signature.
- **Identifier la couche** : côté API `lib.rs` → module de la feature → stockage ; côté front `routes/` → `lib/components/` → `lib/` (logique pure) → `lib/api.ts`. Placer le code au bon endroit.
- **Logique pure du front dans `lib/*.ts`**, testée par Vitest : c'est elle qui porte les 60 % de couverture du Quality Gate.
- **Questionner si flou** : si la demande est ambiguë, poser la question plutôt que de deviner.

### Pendant l'écriture

- **KISS / YAGNI** : pas de pattern si 3 lignes suffisent.
- **Respecter les conventions existantes** : style, nommage, structure.
- **Commentaire uniquement pour un *pourquoi*** non évident (workaround, contrainte externe, décision contre-intuitive).
- **Pas de code mort** : supprimer, ne pas commenter.
- **Validation aux boundaries uniquement** : pas de défensif interne inutile.

### Interdits

- Modifier du code non lu
- Inventer une API, une prop ou un composant qui n'existe pas
- Ajouter une dépendance sans justification (+ check de maintenance et de CVE)
- Bypasser la validation aux boundaries
- Logger un token, un mot de passe, ou des données personnelles en clair
- Committer un secret ou un fichier d'environnement avec de vraies valeurs
- Écrire de la syntaxe Svelte 4 (`export let`, `$:`, `on:click`)
- Pousser directement sur `main`, ou merger une PR dont la CI ou le Quality Gate est rouge
- SSH depuis la CI vers un serveur
- Ajouter une licence à la liste blanche sans avoir vérifié qu'elle est libre **et** compatible AGPL-3.0 (liste de la FSF), ou une CVE à `.trivyignore` sans justification
- Référencer une image tierce par un tag mobile (`latest`, `1-alpine`...) ou sans digest `sha256`, n'importe où (Containerfile, quadlet, CI)
- Faire tourner un conteneur en root, lui rendre une capability, retirer `ReadOnly` ou `NoNewPrivileges`
- Utiliser une dépendance sous licence non libre (propriétaire, non commerciale, « source available » : BUSL, SSPL, Commons Clause...) ou incompatible avec l'AGPL-3.0
- Copier du code d'un autre projet sans vérifier que sa licence est compatible AGPL-3.0 (snippets de blog ou de Stack Overflow compris : s'inspirer, réécrire)

### Gestion d'erreurs

- **Ne jamais avaler une erreur** : pas de `let _ =` sur un `Result` qui compte, pas de `catch {}` vide. On log (sans PII) **et** on remonte, ou on définit un fallback explicite et visible.
- **Erreurs attendues** (404, validation, quota) : réponse typée (`StatusCode` + `ProblemDetails`), pas de `panic!`. L'inattendu devient un 500 sans détail interne.
- **Côté front** : une erreur d'API s'affiche à l'utilisateur (le client `lib/api.ts` lève une `Error` avec le statut), jamais ignorée en silence.

### Logs

- **`tracing`** avec champs structurés (`tracing::info!(cell = %addr, "allocated")`), pas d'interpolation dans le message.
- **Jamais de PII ni de secrets.**
- **Pas de `println!` ni de `console.log`** en code livré.

### Tests & validation

Tests d'intégration du `Router` (`backend/tests/`) pour chaque endpoint qui porte une règle ; Vitest sur la logique pure du front (`*.test.ts` à côté du module). Les composants UI ne sont pas testés automatiquement : plan de test manuel. Tester ce qui casserait la démo, et garder la couverture Vitest au-dessus de 60 %.

- **Les lancer avant de pousser** (`cargo test`, `npm run check && npm run coverage`) : un aller-retour CI coûte plusieurs minutes.
- **Décrire le plan de test dans la réponse** — pas seulement « c'est fait ».
- **Après modif UI** : lister les écrans / flows à revalider.
- **Après modif API** : donner la requête à rejouer (URL, payload, statut attendu).

### Workflow Git

- **Branches** : `main` = prod (protégée par le Quality Gate SonarCloud). **Une branche par PR**, créée depuis `main` à jour : `feat/<sujet>`, `fix/<sujet>`, `docs/<sujet>`, `ci/<sujet>`. Jamais de commit direct sur `main`. Une branche mergée n'est plus réutilisée : la suite part d'une nouvelle branche.
- **PR vers `main` régulières** : une PR par incrément démontrable, petite. On merge quand la CI et le Quality Gate sont verts ; le merge déploie sur phobos.
- **Merge** : *merge commit* (pas de squash).
- **Commits fréquents** : commiter et pousser à chaque étape qui compile et passe ses tests (pas d'accumulation de travail non poussé) : régularité Heijunka du défi Toyota.
- **Commits atomiques** : un commit par fonctionnalité ou changement logique. Commits réguliers (défi Toyota : 20 minimum).
- **Message de commit** : en anglais, **une seule ligne**, courte et concise, à l'impératif. **Pas de corps ni de description.**
- **Aucune signature** : jamais de trailer `Co-Authored-By`, ni de mention « Generated with Claude Code », dans les commits comme dans les PR.
- **Autorisation** : Claude peut créer des branches, commiter, pousser et ouvrir des PR sans demander. Il ne merge **jamais** une PR (le merge déploie : c'est ma décision).
- **Si le déploiement casse** : corriger vers l'avant (branche `fix/...`, nouvelle PR) ; retour arrière d'urgence : relancer `deploy.yml` (*Run workflow*) sur un commit précédent de `main`.

### Svelte 5 / SvelteKit 3

- **Runes uniquement** : `$state`, `$derived`, `$effect`, `$props()` ; événements en attributs (`onclick`). Pas de `export let`, de `$:` ni d'`on:click` : beaucoup de tutos et de suggestions générées utilisent encore l'ancienne syntaxe, la refuser.
- **`$effect` seulement pour un vrai effet de bord**, avec sa fonction de nettoyage. Une valeur calculée passe par `$derived`.
- **SvelteKit 3** : la config vit dans `vite.config.ts` (options de `sveltekit()`), il n'y a pas de `svelte.config.js`. Les imports internes passent par l'import map `#lib/...` **avec l'extension** (`#lib/api.ts`, `#lib/components/Card.svelte`) ; `$lib` n'existe plus.
- **Un seul client HTTP** (`lib/api.ts`) : une page n'appelle jamais `fetch` directement.
- **`adapter-static` en SPA** (`ssr = false`) : pas de `load` serveur ni de form actions ; tout appel à l'API part du navigateur.

### Déploiement

- **Images épinglées par digest, toujours** : chaque image tierce (`FROM`, Trivy) est référencée par le `sha256` de son **index multi-arch**, jamais par un tag mobile. Le tag **exact** (`rust:1.100.1-alpine3.24`) est noté en commentaire juste au-dessus. Référence en **digest seul** (`image@sha256:...`) : podman/buildah refusent tag + digest ensemble. Pas de ligne `# syntax=` dans le Containerfile.
- **Mettre à jour une image** : choisir le nouveau tag exact, relever son digest (`docker buildx imagetools inspect <image:tag>`), remplacer digest **et** commentaire partout (`grep -rn "<ancien digest>"`), puis relancer tests et scan. La toolchain de `rust-toolchain.toml` suit la version de l'image Rust.
- **Image finale `FROM scratch`** (défi dRAMe) : le binaire seul, utilisateur `65534`, `/data` pour les données. Rien d'autre n'y entre ; une sonde ou un outil passe par une sous-commande du binaire.
- **Conteneur durci** : quadlet avec `ReadOnly=true`, `DropCapability=ALL`, `NoNewPrivileges=true`, healthcheck et `Notify=healthy`.
- **Scan des vulnérabilités** (CI) : bloquant sur HIGH et CRITICAL **corrigeables** (`--ignore-unfixed`). Corriger d'abord ; en dernier recours, une ligne dans `.trivyignore` avec un commentaire qui justifie et une date de réexamen.
- **Scan des licences** (CI) : dépendances npm **dev comprises** (avec SvelteKit tout est en `devDependencies`, mais une partie est embarquée dans le bundle). Les crates Rust ne sont pas couvertes par Trivy : vérifier la licence à la main avant chaque `cargo add`.
- **phobos** : Podman en **rootless**, quadlets dans `~/.config/containers/systemd/` de l'utilisateur du runner (`WantedBy=default.target`, linger actif), installés par `deploy/deploy.sh` à chaque déploiement : modifier `deploy/quadlet/`, jamais les fichiers sur place.
- **Secrets** : secrets Podman ou GitHub, jamais dans un fichier versionné.

### Pièges Windows / PowerShell

- **Scripts `.ps1` : encodage UTF-8 avec BOM obligatoire.** Windows PowerShell 5.1 lit un `.ps1` sans BOM en ANSI : les accents deviennent du mojibake et cassent le parsing.
- **Ne jamais faire un remplacement de masse avec `Get-Content` / `Set-Content`.** Utiliser l'outil d'édition, ou `[System.IO.File]::ReadAllText` / `WriteAllText` en UTF-8 explicite. Détection : `Select-String -Pattern 'Ã.|â€'`.
- **Heredoc Git Bash** : un `\\` dans un heredoc non quoté devient `\`. Pour du code avec des antislashs (regex), passer par l'outil d'écriture.
- **Fins de ligne** : `.gitattributes` force LF pour les scripts shell et tout `deploy/quadlet/`. Ils doivent arriver en LF sur phobos.
- **Git Bash convertit les chemins** commençant par `/` passés à `docker run` / `docker exec` : préfixer par `MSYS_NO_PATHCONV=1`.

## Conventions de nommage

- **Rust** : `snake_case` pour fonctions, variables et modules ; `PascalCase` pour types et traits ; `SCREAMING_SNAKE_CASE` pour les constantes. **TypeScript** : camelCase pour les variables et fonctions, PascalCase pour les types.
- **Identifiants en anglais** — voir « Langue ».
- **Fichiers** : composants Svelte en `PascalCase.svelte`, modules TS de `lib/` en `kebab-case.ts`, routes SvelteKit en kebab-case, modules Rust en `snake_case.rs`.

## Langue

- **Identifiants de code en anglais** — noms de fonctions, de méthodes, de variables, de paramètres, de propriétés. Sans exception.
- **Types : anglais par défaut.** Le français n'est toléré que pour un concept métier du sujet sans équivalent anglais juste. Dans le doute, anglais.
- **Commentaires en français**, en texte simple : ASCII de préférence, jamais d'emoji, de cadres ni d'ASCII-art dans le code.
- **Contenu, UI et données métier en français** (sauf si le sujet impose une autre langue).
- **Messages de commit en anglais** (voir « Workflow Git »).
