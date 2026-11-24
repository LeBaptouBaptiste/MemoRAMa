# itherys-app — Nuit de l'info 2026 (équipe Itherys)

Squelette prêt à déployer : **ASP.NET Core 11** (C# 15) (API minimale + EF Core/PostgreSQL) · **SvelteKit** (TS) · **Podman Quadlet** sur Phobos derrière NPM · **GitHub Actions** (déploiement par un runner auto-hébergé).

```
backend/                     API (.NET 11, C# 15) + tests xUnit, Containerfile multi-stage (cible `test`)
frontend/                    SvelteKit + adapter-node + vitest, Containerfile multi-stage (cible `test`)
deploy/quadlet/              unités Quadlet, env, create-secrets.sh, deploy.sh (voir son README)
scripts/rename-app.sh        renomme l'app dans tout le dépôt
.github/workflows/ci.yml     PR vers main -> tests, images, Trivy (vulnérabilités + licences libres)
.github/workflows/deploy.yml merge sur main -> tests, images GHCR (tag SHA), déploiement sur Phobos
.github/trivy-licenses.yaml  liste blanche des licences libres acceptées
compose.yaml                 base + API en local
```

## Licence

[AGPL-3.0-only](./LICENSE). Toute version modifiée de l'app mise en ligne doit proposer son code source à ses
utilisateurs (article 13). Les dépendances doivent être sous licence libre **compatible AGPL-3.0** : la CI le vérifie
sur chaque PR (liste blanche `.github/trivy-licenses.yaml`).

## Lancer en local

```sh
docker compose up --build                  # base + API sur http://localhost:5080 (DB_PORT=5439 si 5432 est pris)
cd frontend && npm install && npm run dev  # http://localhost:5173, /api proxifié vers :5080
```

Pour l'API à chaud : `docker compose up -d db` puis `cd backend && dotnet watch --project Api` (même port 5080).

Tests : `cd backend && dotnet test` · `cd frontend && npm run check && npm test`.

**Nouvelle migration EF** : `cd backend && dotnet tool restore && dotnet ef migrations add <Nom> --project Api`
(elle est appliquée automatiquement au démarrage de l'API).

## Déployer

On travaille sur `dev` et on ouvre régulièrement une **PR `dev` → `main`**. La PR lance `ci.yml` sur les runners
GitHub : tests, images, scan **Trivy** des vulnérabilités (bloquant sur HIGH/CRITICAL corrigeables) et des
**licences** (libres uniquement). On merge quand c'est vert.

Le merge lance `deploy.yml` : tests, images poussées sur GHCR (`ghcr.io/lebaptoubaptiste/itherys-app-api|web:<sha>`),
puis le runner de Phobos (label `phobos-itherys-app`) lance `sudo itherys-app-deploy <sha> <acteur>`. Pas de SSH.

Installation unique sur Phobos (secrets, unités, routes NPM, runner) : **[deploy/quadlet/README.md](deploy/quadlet/README.md)**.

Secrets : aucun à créer côté GitHub (`GITHUB_TOKEN` suffit). Le mot de passe PostgreSQL et la chaîne de connexion
sont des secrets Podman générés sur Phobos par `create-secrets.sh`, jamais dans le dépôt.

> Le runner auto-hébergé ne sert qu'à `deploy.yml` (push sur `main` ou lancement manuel). Ne jamais faire tourner un
> job `pull_request` dessus. Dépôt privé sur GitHub Free : pas de protection de branche, la règle est de toujours
> passer par une PR avec la CI verte.

## Renommer l'app

```sh
bash scripts/rename-app.sh <nouveau-nom>   # fichiers deploy/quadlet/ et toutes les occurrences, puis git diff + commit
```

Puis renseigner le domaine (`ORIGIN` dans `deploy/quadlet/<nom>.env`). Si Phobos est déjà installé sous l'ancien nom,
refaire l'installation de `deploy/quadlet/README.md` (secrets, unités, commande de déploiement, sudoers, runner avec
le nouveau label) et retirer les anciennes unités. Nouveau nom = **nouvelle base vide** : renommer tôt.
