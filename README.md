# MemoRAMa — Nuit de l'info 2026 (équipe Itherys)

**En ligne : https://memorama.baptiste-vidal.fr** (et `curl memorama.baptiste-vidal.fr/0x1F` dans un terminal)

Le musée des réussites de l'Humanité (2006-2046), rangé dans une barrette de RAM : chaque case mémoire contient une
invention. La zone **ROM** expose les réussites permanentes du musée ; en zone **RAM**, les visiteurs font `MALLOC`
pour exposer leur propre invention pendant une durée limitée, puis `FREE`. Des visites guidées, sous forme de
programmes (`LS`, `RUN SANTE`, `STEP`, `HALT`), parcourent les salles case par case.

**Stack** : **Rust** (Axum, tokio, tower) · **SvelteKit** (Svelte 5, TS) en SPA **embarquée dans le binaire** ·
image `FROM scratch` (~2 Mo) · **Podman Quadlet** rootless sur phobos derrière Caddy · **GitHub Actions**.

```
backend/                     serveur Rust : API, front embarqué, sonde healthcheck, tests d'intégration
frontend/                    SvelteKit + adapter-static + Vitest (couverture LCOV)
Containerfile                build du front -> tests + binaire musl statique -> FROM scratch
deploy/deploy.sh             déploiement local sur phobos (build podman, quadlets, rollback)
deploy/quadlet/              unités Quadlet --user (conteneur + volume)
.github/workflows/ci.yml     CI du template ContainerMaxxing : image, Trivy, Dockle, SBOM ; GHCR signé (cosign) sur main
.github/workflows/checks.yml PR vers main -> fmt, clippy, tests, couverture Vitest, licences npm
scripts/scan.sh              scan local de l'image (Trivy + Dockle), mêmes seuils que la CI
.github/workflows/deploy.yml merge sur main -> deploy.sh sur le runner auto-hébergé de phobos
```

## Défis

| Défi | Où le voir |
|---|---|
| **IA qu'à demander** | Serveur MCP sur `/mcp` : lister, chercher, lire, ajouter, modifier et supprimer (avec confirmation) les inventions. Voir [Brancher une IA](#brancher-une-ia-mcp). |
| **curl-moi ça** | `curl memorama.baptiste-vidal.fr/0x1F` renvoie la fiche en texte, 80 colonnes, avec le dump hexa + ASCII de la case ; `curl memorama.baptiste-vidal.fr` donne le sommaire. Même adresse que la page : `curl`, `wget` ou `Accept: text/plain` reçoivent le texte, un navigateur la page. |
| **Développez façon TPS** | Workflow `appeler-tps-challenge.yml` tel que fourni, `main` protégée par le Quality Gate SonarCloud, couverture Vitest en LCOV (60 % exigés, plus de 95 % atteints), une petite PR par incrément et des commits réguliers. |
| **dRAMe** | `ghcr.io/lebaptoubaptiste/memorama:main`, signée cosign : `FROM scratch` avec le seul binaire musl statique, 1,7 Mo à télécharger. `scripts/offline-test.sh` la lance sans réseau, en lecture seule, sans capability, et vérifie son budget de taille. |
| **GreenSkill** | Skill Claude `/greenskill` et son rapport : voir [Sobriété](#sobriété-greenskill). |

## Licence

[AGPL-3.0-only](./LICENSE). Toute version modifiée de l'app mise en ligne doit proposer son code source à ses
utilisateurs (article 13). Les dépendances doivent être sous licence libre **compatible AGPL-3.0** : la CI vérifie
celles du front sur chaque PR (liste blanche `.github/trivy-licenses.yaml`).

## Sobriété (GreenSkill)

Le skill Claude [`greenskill`](.claude/skills/greenskill/SKILL.md) audite le projet couche par couche (rendu 3D,
chargement, Rust, MCP, image, CI) avec des motifs vérifiables, corrige une cause par commit et mesure chaque gain.
Dans Claude Code : `/greenskill`. Dernier rapport : [docs/greenskill.md](docs/greenskill.md).

## Lancer en local

```sh
# Tout-en-un : image complète (tests compris), puis http://localhost:18080
docker build -f Containerfile -t local/memorama:dev .
docker run --rm --read-only --cap-drop ALL -p 18080:8080 local/memorama:dev

# Dev à chaud
cd backend && cargo run                    # http://localhost:8080
cd frontend && npm ci && npm run dev       # http://localhost:5173, /api et /health proxifiés vers :8080
```

Tests : `cd backend && cargo test` · `cd frontend && npm run check && npm run coverage`.

## Brancher une IA (MCP)

Le binaire sert un serveur MCP (Streamable HTTP, sans session) sur `/mcp`, avec six outils :

- **Lecture libre** : `list_cells` (filtres salle, époque, zone), `search_cells` (mots-clés, accents ignorés),
  `get_cell`.
- **Écriture** : `create_cell`, `update_cell`, `delete_cell`, au nom du compte réservé `assistant`, avec le quota (3
  cases) et les règles de contenu du site. `delete_cell` ne supprime rien sans `confirm: true`, à n'envoyer qu'après
  l'accord de l'utilisateur.

L'écriture demande le jeton `MCP_TOKEN` (32 caractères au moins) dans l'en-tête `Authorization: Bearer`. Sans
`MCP_TOKEN`, le serveur reste en lecture seule. Une requête qui porte un en-tête `Origin` (donc un navigateur) est
refusée.

```sh
mkdir -p secrets && openssl rand -hex 24 > secrets/mcp-token    # secrets/ : ni commité, ni envoyé au build
MCP_TOKEN="$(cat secrets/mcp-token)" docker run --rm -e MCP_TOKEN -p 18080:8080 local/memorama:dev
claude mcp add --transport http memorama http://localhost:18080/mcp   --header "Authorization: Bearer $(cat secrets/mcp-token)"
npx @modelcontextprotocol/inspector                               # Streamable HTTP, http://localhost:18080/mcp
```

## Déployer

Chaque changement part d'une branche créée depuis `main` (`feat/...`, `fix/...`, `docs/...`, `ci/...`), une branche
par PR, mergée par *merge commit*. La PR lance `ci.yml` et `checks.yml` (runners GitHub) et l'analyse SonarCloud ;
`main` n'accepte le merge que si le **Quality Gate** est vert. On ne pousse jamais directement sur `main`.

Le merge lance `deploy.yml` sur le runner auto-hébergé de **phobos** (label `phobos`, utilisateur non-root), qui exécute
`deploy/deploy.sh` **en local** : `podman build`, installation des quadlets dans `~/.config/containers/systemd/`,
`systemctl --user restart memorama`, et retour à l'image précédente si le healthcheck échoue. Aucun SSH.

Exposition : Caddy sur Charon ([`deploy/caddy/Caddyfile`](deploy/caddy/Caddyfile)) → `192.168.200.10:12046` → conteneur
`:8080`. Le pare-feu de phobos n'ouvre le port 12046 qu'à Charon : l'app se fie à l'en-tête `X-Real-IP` que Caddy
écrase. En HTTP, Caddy sert le mode texte à `curl`, `wget` et `httpie`, et renvoie tout le reste vers HTTPS.

### Installation unique sur phobos

1. Créer l'utilisateur du runner (non-root) et activer ses services utilisateur sans session :
   `sudo loginctl enable-linger <utilisateur>`.
2. Enregistrer le runner GitHub Actions de ce dépôt avec le label `phobos`, en service.
3. Dans GitHub, *Settings → Actions → General* : exiger l'approbation des workflows des contributeurs extérieurs
   (dépôt public). `deploy.yml` ne réagit qu'aux pushs sur `main` et au lancement manuel.
4. Facultatif : pour ouvrir l'écriture par MCP et la modération, créer les secrets Podman de l'utilisateur du runner
   (`printf '%s' "$jeton" | podman secret create memorama-mcp -`, idem `memorama-admin`), puis ajouter par PR à
   `deploy/quadlet/memorama.container` les lignes `Secret=memorama-mcp,type=env,target=MCP_TOKEN` et
   `Secret=memorama-admin,type=env,target=ADMIN_PASSWORD`. Le quadlet est réinstallé à chaque déploiement : une
   modification faite sur place serait écrasée.

Le premier merge sur `main` installe et démarre le service. Retour arrière d'urgence : relancer `deploy.yml`
(*Run workflow*) sur un commit précédent de `main`.
