# itherys-app — Nuit de l'info 2026 (équipe Itherys)

Squelette prêt à déployer : **ASP.NET Core 11** (C# 15) (API minimale + EF Core/PostgreSQL) · **SvelteKit** (TS) · **Caddy** en proxy interne · **podman quadlets** sur phobos · **GitHub Actions** sur un runner auto-hébergé.

```
backend/                 API (.NET 11, C# 15) + tests xUnit, Containerfile multi-stage (cible `test`)
frontend/                SvelteKit + adapter-node + vitest, Containerfile multi-stage (cible `test`)
deploy/Caddyfile         proxy interne : /api/* et /health -> API, le reste -> front
deploy/quadlets/         modèles .container/.network/.volume ({{APP_NAME}}, {{TAG}}… remplis au déploiement)
deploy/deploy.sh         déploiement sur phobos (lancé par la CI)
deploy/bootstrap-phobos.sh   préparation unique de phobos (utilisateur, podman, runner)
.github/workflows/ci.yml     PR vers main -> tests, images, Trivy (vulnérabilités + licences libres)
.github/workflows/deploy.yml merge sur main -> build sur phobos -> push GHCR -> déploiement
.github/trivy-licenses.yaml  liste blanche des licences libres acceptées
.env                     config centrale (nom de l'app, ports, URL) — sans secrets
compose.yaml             stack locale
```

## Licence

[AGPL-3.0-only](./LICENSE). Toute version modifiée de l'app mise en ligne doit proposer son code source à ses
utilisateurs (article 13). Les dépendances doivent être sous licence libre **compatible AGPL-3.0** : la CI le vérifie
sur chaque PR (liste blanche `.github/trivy-licenses.yaml`).

## Lancer en local

```sh
docker compose up --build        # ou: podman compose up --build
```
→ http://localhost:8080 (front) · http://localhost:8080/api/hello · http://localhost:8080/health

Si le port 5432 est déjà pris : `DB_PORT=5439 docker compose up --build`.

**Dev avec rechargement à chaud** (la base tourne dans compose) :
```sh
docker compose up -d db
cd backend && dotnet watch --project Api          # http://localhost:5080
cd frontend && npm install && npm run dev         # http://localhost:5173, /api proxifié vers :5080
```
Tests : `cd backend && dotnet test` · `cd frontend && npm run check && npm test`.

**Nouvelle migration EF** : `cd backend && dotnet tool restore && dotnet ef migrations add <Nom> --project Api`
(elle est appliquée automatiquement au démarrage de l'API).

## Déployer

On travaille sur `dev` et on ouvre régulièrement une **PR `dev` → `main`**. La PR lance `ci.yml` sur les
runners GitHub : tests, build des images, scan **Trivy** des vulnérabilités (bloquant sur HIGH/CRITICAL corrigeables)
et des **licences** (libres uniquement, liste blanche `.github/trivy-licenses.yaml`). On merge quand c'est vert.

Le merge (push sur `main`) lance `deploy.yml` sur phobos : tests (dans les builds `--target test`) → images → push sur GHCR
(`ghcr.io/<owner>/<APP_NAME>-backend|frontend:<sha>`, jamais de tag `latest`) → `deploy/deploy.sh` sur phobos,
qui génère les quadlets dans `~/.config/containers/systemd/`, crée le secret de la base, fait
`systemctl --user daemon-reload` + `restart`, puis vérifie `/health`. Relance manuelle : onglet *Actions* → *Run workflow*.

### Préparation unique de phobos

1. GitHub → *Settings → Actions → Runners → New self-hosted runner* : copier le **token** (valide 1 h).
2. Sur phobos, en root :
   ```sh
   curl -fsSLO https://raw.githubusercontent.com/<owner>/<repo>/main/deploy/bootstrap-phobos.sh
   sudo bash bootstrap-phobos.sh https://github.com/<owner>/<repo> <TOKEN> itherys
   ```
   Le script crée l'utilisateur non-root `itherys`, installe podman (≥ 4.4 requis), active le *linger*
   et installe le runner (labels `self-hosted,phobos`) en service systemd **utilisateur**. Il est idempotent.
3. Dans le proxy existant de phobos, faire pointer le domaine vers `127.0.0.1:8080` (`HTTP_PORT`), puis
   renseigner `PUBLIC_URL` dans `.env`. Exemples :
   ```nginx
   location / {
       proxy_pass http://127.0.0.1:8080;
       proxy_set_header Host $host;
       proxy_set_header X-Forwarded-For $proxy_add_x_forwarded_for;
       proxy_set_header X-Forwarded-Proto $scheme;
       proxy_http_version 1.1;
       proxy_set_header Upgrade $http_upgrade;
       proxy_set_header Connection "upgrade";
   }
   ```
   ```caddy
   app.example.org {
       reverse_proxy 127.0.0.1:8080
   }
   ```

### Secrets (GitHub → *Settings → Secrets and variables → Actions*)

| Secret | Requis | Rôle |
|---|---|---|
| `GITHUB_TOKEN` | automatique | push des images sur GHCR (`packages: write`), rien à créer |
| `DB_PASSWORD` | non | mot de passe Postgres utilisé **au premier déploiement seulement** ; si absent, un mot de passe aléatoire est généré sur phobos |

Pas de SSH ni de clé : le runner tourne sur phobos. Le mot de passe de la base est stocké en
**podman secret** (`<APP_NAME>-db-password`), injecté dans Postgres et l'API, et n'est jamais écrit dans le dépôt.
Le modifier après coup n'a aucun effet sur une base déjà initialisée.

> Runner auto-hébergé : seul `deploy.yml` l'utilise, sur `push main` ou déclenchement manuel. La CI des PR tourne sur
> les runners GitHub : ne jamais faire tourner un job `pull_request` sur phobos (une PR de fork exécuterait son code sur le serveur).

Dépôt privé sur GitHub Free : pas de protection de branche, rien n'empêche techniquement un push direct sur `main`.
La règle est de toujours passer par une PR avec la CI verte.

### Débogage sur phobos (en tant que `itherys`)

```sh
systemctl --user status 'itherys-app-*'
journalctl --user -fu itherys-app-backend
podman ps
```
Retour arrière : relancer le workflow sur un ancien commit, ou
`deploy/deploy.sh ghcr.io/<owner>/itherys-app <ancien-sha>` (après un `podman pull` des deux images).

## Renommer l'app

1. Changer `APP_NAME` (et `PUBLIC_URL`) dans **`.env`**, c'est tout côté code et infra : images, conteneurs,
   quadlets, réseau, volume et secret en dérivent.
2. Push. Le déploiement arrête et supprime les anciens quadlets, puis démarre les nouveaux.
3. Mettre à jour la conf du proxy existant si le domaine change.

⚠️ Le nouveau nom = **nouvelle base vide** (nouveau volume). Renommer tôt dans la nuit ; l'ancien volume
reste sur phobos (`podman volume rm <ancien>-db-data` pour le supprimer). Le titre de ce README et le texte
affiché dans le front sont à adapter à la main.
