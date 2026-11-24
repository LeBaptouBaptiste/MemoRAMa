# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project Overview

Participation de l'équipe **Itherys** (Baptiste, seul) à la **Nuit de l'info 2026**. Le sujet et les défis sont annoncés le jour J à 16h ; on code jusqu'au lendemain matin. Le dépôt est un **squelette préparé à l'avance** (autorisé par l'organisation) : une app vide mais déployée automatiquement, pour ne coder que le sujet pendant la nuit.

- **Contrainte n°1 : le temps.** Seul, une nuit. Chaque choix privilégie ce qui se livre vite et se démontre : une feature finie et déployée vaut mieux que trois à moitié faites.
- **Licence** : **AGPL-3.0-only** (`LICENSE`, texte officiel de la FSF). Les dépendances doivent être libres **et** compatibles AGPL-3.0.
- **Nom de l'app** : provisoire (`itherys-app`), choisi après l'annonce du sujet. Il préfixe les fichiers et ressources de `deploy/quadlet/`, les images, le workflow de déploiement et `compose.yaml` ; `scripts/rename-app.sh <nom>` le change partout (voir README, « Renommer l'app »). Le domaine public sera choisi avec le nom.
- **État** : squelette en place (API `/health` + `/api/hello`, front qui l'appelle, CI/CD vers Phobos). Le sujet n'est pas encore connu.

### Sujet (à remplir à 16h)

- **Sujet** : _à venir_
- **Défis visés** : _à venir_
- **Nom définitif** : _à venir_

Branche de prod : `main`. Branche de travail : `dev`. **Chaque PR `dev` → `main` passe la CI (tests + Trivy), son merge déploie en prod.**

## Stack technique

| Couche | Technologie |
|---|---|
| Backend | ASP.NET Core (.NET 11 STS, C# 15), Minimal APIs, un seul projet `Api` |
| Base de données | PostgreSQL 18, EF Core + Npgsql, migrations EF appliquées **au démarrage de l'API** |
| Front | SvelteKit 3 (Svelte 5, runes) + TypeScript, `adapter-node` (SSR possible) |
| Tests | xUnit + `WebApplicationFactory` (EF InMemory) côté .NET, Vitest + `svelte-check` côté front |
| CI (PR) | GitHub Actions, runners hébergés : tests, images, Trivy vulnérabilités (HIGH/CRITICAL) et licences (libres uniquement) |
| CD (merge) | GitHub Actions : images sur GHCR (tag SHA), puis runner auto-hébergé sur Phobos → `sudo itherys-app-deploy` |
| Prod | Phobos : Debian 13, Podman 5.4 en root, Quadlet (`/etc/containers/systemd/`) |
| Exposition | NPM (`proxyweb_app`, TLS) : `/` → web `:3000`, `/api` et `/health` → API `:8080` (même origine, pas de CORS) |

Versions épinglées : `backend/global.json`, versions exactes dans les `.csproj`, `frontend/package-lock.json`. Ne jamais deviner un numéro de version : vérifier la dernière stable compatible (paquets EF/ASP.NET en 11.x, alignés sur le runtime).

**.NET 11 (choix du 24 nov.)** : STS mais supporté jusqu'au 14 nov. 2028, comme .NET 10 LTS. Versions `.0` toutes récentes (11.0.0 sorti le 10 nov., EF Core et Npgsql 11.0.0 compris) : sur un comportement inattendu du framework ou d'EF, penser à un bug de jeunesse (issues GitHub, notes de version) avant de tordre notre code. Retour à .NET 10 possible en un commit (`global.json`, TFM, paquets, `dotnet-ef`, lock files, digests des images). Avant d'utiliser une nouveauté de C# 15 ou .NET 11, vérifier sa syntaxe et son statut (stable ou preview) dans la doc officielle plutôt que de mémoire.

## Commands

```bash
# Base + API (http://localhost:5080) ; DB_PORT=5439 si 5432 est pris
docker compose up --build

# Dev à chaud
docker compose up -d db
cd backend && dotnet watch --project Api          # http://localhost:5080
cd frontend && npm run dev                        # http://localhost:5173, /api proxifié vers :5080

# Backend
cd backend
dotnet tool restore                               # dotnet-ef, épinglé dans dotnet-tools.json
dotnet build
dotnet test
dotnet ef migrations add <Name> --project Api     # appliquée au prochain démarrage de l'API

# Front
cd frontend
npm ci
npm run check    # svelte-check + tsc
npm test         # vitest
npm run build    # adapter-node -> build/

# Tests exactement comme la CI (Git Bash : préfixer les docker run par MSYS_NO_PATHCONV=1)
docker build --target test -f backend/Containerfile backend
docker build --target test -f frontend/Containerfile frontend

# Trivy comme la CI (même digest que TRIVY_IMAGE dans .github/workflows/ci.yml)
TRIVY=ghcr.io/aquasecurity/trivy@sha256:8f6bb947dbc528902e11f2f5be52f7b519f6a39d5d148f41166f2040499768fb  # 0.76.2
cd backend && dotnet restore --locked-mode && cd ../frontend && npm ci && cd ..
docker run --rm -v "$PWD:/src:ro" -v "$HOME/.nuget/packages:/root/.nuget/packages:ro" -w /src \
  "$TRIVY" fs --config .github/trivy-licenses.yaml .
docker build -t local/frontend:scan -f frontend/Containerfile frontend
docker run --rm -v /var/run/docker.sock:/var/run/docker.sock "$TRIVY" \
  image --scanners vuln --severity HIGH,CRITICAL --ignore-unfixed --exit-code 1 local/frontend:scan

# Digest d'un tag précis (index multi-arch), pour épingler ou mettre à jour une image
docker buildx imagetools inspect docker.io/library/node:24.22.3-alpine3.24 --format '{{json .Manifest}}'   # champ "digest"
```

Toutes ces commandes fonctionnent. Dès qu'une commande réelle diffère, mettre ce bloc à jour.

## Architecture

```
NuitInfo2026/
|-- CLAUDE.md, README.md
|-- compose.yaml               # local : db + api (le front tourne en `npm run dev`)
|-- scripts/rename-app.sh      # renomme l'app dans tout le dépôt
|-- backend/
|  |-- global.json, App.slnx, Directory.Build.props, dotnet-tools.json, Containerfile (cibles build / test / runtime)
|  |-- */packages.lock.json   # versionnés, restore --locked-mode (CI, image) ; lus par le scan de licences
|  |-- Api/                    # Program.cs (endpoints, DI, migration au démarrage), AppDbContext, Migrations/
|  `-- Api.Tests/              # tests d'intégration (ApiFactory : EF InMemory à la place de Postgres)
|-- frontend/
|  |-- vite.config.ts          # config SvelteKit 3 (adapter-node), proxy /api du dev, vitest
|  |-- Containerfile           # cibles deps / test / build / runtime
|  `-- src/
|     |-- routes/              # pages
|     `-- lib/                 # api.ts (client HTTP unique), logique pure + *.test.ts à côté
|-- deploy/
|  `-- quadlet/                # unités Quadlet + itherys-app.env, create-secrets.sh, deploy.sh, README (installation)
`-- .github/
   |-- workflows/ci.yml        # PR vers main : tests, images, Trivy vulnérabilités + licences
   |-- workflows/deploy.yml    # push sur main (merge) : tests, images GHCR, déploiement sur Phobos
   `-- trivy-licenses.yaml     # liste blanche des licences libres acceptées
```

**Flux** : navigateur → NPM (TLS) → front (`itherys-app-web:3000`) ou API (`172.22.200.11:8080`, IP fixe sur `proxyweb`) → Postgres (réseau interne `itherys-app`). En local, le proxy de Vite joue le rôle de NPM. Le front appelle l'API en **même origine** (`/api/...`) depuis le navigateur ; un `load` côté serveur SvelteKit ne peut pas utiliser une URL relative vers `/api` (il tomberait sur le front lui-même).

**CI** (`ci.yml`, chaque PR vers `main`, runners GitHub) : job `build` (tests en `--target test`, images, scan Trivy des vulnérabilités des deux images) et job `licenses` (restore NuGet + `npm ci`, scan Trivy des licences) en parallèle.

**Déploiement** (`deploy.yml`) : merge sur `main` → tests (`--target test`) → images `ghcr.io/lebaptoubaptiste/itherys-app-api|web:<sha>` → job sur le runner `phobos-itherys-app` (utilisateur sans droits, sudoers limité à `itherys-app-deploy`) → pull `:<sha>`, retag local `:latest`, `systemctl restart` API + web, retour aux anciennes images si un healthcheck échoue. Secrets Podman `itherys-app-db-password` et `itherys-app-connection-string`, créés une fois par `create-secrets.sh`. Installation : `deploy/quadlet/README.md`.

## Conventions

- **API REST** : routes sous `/api/<ressource>` au pluriel en kebab-case, JSON en `camelCase`, erreurs en `ProblemDetails` (RFC 9457, `AddProblemDetails` + `UseExceptionHandler` déjà en place). `/health` reste hors de `/api`.
- **DTOs immuables** : `record` côté C#, types `readonly` côté TS. Jamais d'entité EF renvoyée telle quelle.
- **Unités dans les noms de champs** quand la valeur en a une : `duration_s`, `weight_kg`, `distance_m`.
- **Dates** : stockées en UTC (`DateTimeOffset.UtcNow`, `timestamptz`). Npgsql refuse un `DateTimeOffset` non UTC.
- **Organisation backend** : tant que `Program.cs` reste lisible, les endpoints y vivent. Dès qu'une feature dépasse ~3 endpoints, la sortir dans `Api/Features/<Feature>/` (endpoints + service + DTOs, extension `Map<Feature>Endpoints`). Pas de couche « Services » fourre-tout.
- **Svelte 5 uniquement** : runes `$state`, `$derived`, `$effect`, `$props()`.
- **Nom de l'app** : jamais en dur dans le code. Côté API, `APP_NAME` (configuration) ; côté infra, `{{APP_NAME}}` dans les modèles.

## Environment

| Variable | Où | Rôle |
|---|---|---|
| `APP_NAME`, `ASPNETCORE_ENVIRONMENT` | compose / `itherys-app.env` | Nom affiché par l'API, environnement |
| `DB_PORT` | shell (local) | Port hôte de Postgres en compose (défaut 5432) |
| `ConnectionStrings__Default` | compose / secret Podman `itherys-app-connection-string` | Connexion Postgres |
| `ORIGIN` | `itherys-app.env` | URL publique pour SvelteKit (`adapter-node`, CSRF des form actions) |

- **Versionnés** : `itherys-app.env` (aucun secret), `appsettings.Development.json` (mot de passe `dev` de la base locale uniquement).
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
- Structure cohérente avec l'existant (arborescence, DI, patterns déjà en place)
- **TypeScript strict**, aucun `any`. Si un `any` est inévitable, le justifier par un commentaire.

**Checklist avant livraison** :
- [ ] Un dev qui découvre le code le comprend sans explication orale ?
- [ ] Chaque unité a une seule raison de changer ?
- [ ] Zéro duplication introduite ?

#### 2. Optimisation

**Principe** : optimiser là où ça compte, pas partout.

- **N+1** : aucune requête dans une boucle sans justification — batcher (`Contains`, `Include` ciblé, JOIN)
- **Requêtes ciblées** : projection `Select` vers un DTO, `AsNoTracking()` en lecture
- **Async** : `async/await` jusqu'au bout, jamais de `.Result` / `.Wait()`
- **Agrégats en SQL** (`GroupBy` traduit par EF), pas des milliers de lignes chargées en mémoire
- **Front léger** : imports ciblés, pas de dépendance lourde pour un besoin trivial

**Checklist avant livraison** :
- [ ] Aucune requête dans une boucle ?
- [ ] Aucun blocage synchrone ?
- [ ] Le coût est justifié par le besoin réel ?

#### 3. Sécurité

**Principe** : tout input externe est hostile. Toute faille détectée est signalée, même hors scope. L'app est publique dès le premier push.

- **Zéro secret hardcodé** : configuration / env / secrets podman, jamais committés avec de vraies valeurs
- **Requêtes paramétrées** obligatoires — la concaténation dans une requête est un bloquant immédiat
- **Validation aux boundaries** : endpoints REST, uploads, données importées (types, bornes, existence des références)
- **Autorisation serveur** : ne jamais faire confiance au client pour une décision sensible
- **Logs sans PII ni secrets**
- **Surface d'attaque minimale** : pas d'endpoint exposé sans besoin
- **Dépendances** : pas d'ajout de package sans justification + check de maintenance + check CVE + **licence libre compatible AGPL-3.0** (liste blanche `.github/trivy-licenses.yaml` : une licence absente fait échouer la CI ; GPL-2.0-only et EPL-2.0 sont libres mais exclues, car incompatibles)
- **Chaîne d'approvisionnement de la CI** : actions épinglées par SHA de commit (tag en commentaire), Trivy lancé depuis son image épinglée par digest, jamais via `trivy-action` (compromise en mars 2026)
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
- Ouvrir une PR vers `main` avec du code qui ne passe pas `dotnet test` / `npm run check && npm test` : son merge déploie

---

## Règles avant toute modification

### Avant d'écrire du code

- **Lire avant de modifier** : ne jamais toucher à un fichier sans l'avoir lu. Ne jamais inventer une signature, un nom de méthode ou un champ sans l'avoir vérifié.
- **Rechercher l'existant** avant de créer une fonction, une classe ou un composant. Réutiliser > dupliquer.
- **Comprendre l'impact** : identifier les appelants avant de modifier une signature.
- **Identifier la couche** : côté API `Program.cs` / `Features/<Feature>/` → `AppDbContext` ; côté front `routes/` → `lib/components/` → `lib/` (logique pure) → `lib/api.ts`. Placer le code au bon endroit.
- **Questionner si flou** : si la demande est ambiguë, poser la question plutôt que de deviner.

### Pendant l'écriture

- **KISS / YAGNI** : pas de pattern si 3 lignes suffisent.
- **Respecter les conventions existantes** : style, nommage, structure, lifetimes DI.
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
- Committer/pusher au-delà de ce qu'autorise « Workflow Git »
- Écrire de la syntaxe Svelte 4 (`export let`, `$:`, `on:click`)
- Éditer une migration EF déjà appliquée en prod
- Mettre le nom de l'app en dur dans le code C# / TS (l'API lit `APP_NAME`)
- Pousser directement sur `main`, ou merger une PR dont la CI est rouge (dépôt privé sur GitHub Free : aucune protection de branche, la CI est le seul garde-fou)
- Ajouter une licence à la liste blanche sans avoir vérifié qu'elle est libre **et** compatible AGPL-3.0 (liste de la FSF), ou une CVE à `.trivyignore` sans justification
- Référencer une image tierce par un tag mobile (`latest`, `24-alpine`...) ou sans digest `sha256`, n'importe où (Containerfile, compose, quadlet, CI)
- Faire tourner un conteneur en root, lui rendre une capability, retirer `ReadOnly` ou `no-new-privileges` (seule exception : PostgreSQL sur Phobos, voir « Déploiement »)
- Utiliser une dépendance sous licence non libre (propriétaire, non commerciale, « source available » : BUSL, SSPL, Commons Clause...) ou incompatible avec l'AGPL-3.0
- Copier du code d'un autre projet sans vérifier que sa licence est compatible AGPL-3.0 (snippets de blog ou de Stack Overflow compris : ils sont sous CC BY-SA, compatible seulement de façon indirecte, via la GPLv3, avec des obligations d'attribution ; s'inspirer, réécrire)

### Gestion d'erreurs

- **Ne jamais avaler une exception** : pas de `catch {}` vide. Si on catch, on log (sans PII) **et** on remonte, ou on définit un fallback explicite et visible.
- **Erreurs attendues** (404, validation) : `TypedResults.NotFound()`, `TypedResults.ValidationProblem(...)`, pas d'exception comme contrôle de flux. L'inattendu remonte au `UseExceptionHandler` (500 `ProblemDetails`, sans stack trace).
- **Pas de try/catch défensif** autour de code qui ne peut pas échouer.
- **Côté front** : une erreur d'API s'affiche à l'utilisateur (le client `lib/api.ts` lève une `Error` avec le statut), jamais ignorée en silence.

### Logs

- **`ILogger<T>`** avec contexte (opération, identifiants techniques), logs structurés (`{Placeholder}`), pas d'interpolation.
- **Jamais de PII ni de secrets.**
- **Pas de `Console.WriteLine` ni de `console.log`** en code livré.

### Tests & validation

Tests d'intégration de l'API (`Api.Tests`, `ApiFactory`) pour chaque endpoint qui porte une règle ; Vitest sur la logique pure du front (`*.test.ts` à côté du module). Les composants UI ne sont pas testés automatiquement : plan de test manuel. Pas de chasse à la couverture : tester ce qui casserait la démo.

- **Les lancer avant de livrer** (`dotnet test`, `npm run check && npm test`) : la CI de la PR les rejoue, mais un aller-retour CI coûte plusieurs minutes.
- **Décrire le plan de test dans la réponse** — pas seulement « c'est fait ».
- **Après modif UI** : lister les écrans / flows à revalider.
- **Après modif API** : donner la requête à rejouer (URL, payload, statut attendu).
- **Limite connue** : les tests tournent sur EF InMemory, pas sur Postgres (pas de contraintes SQL, pas de transactions réelles). Une requête qui dépend de Postgres se vérifie aussi dans `docker compose up`.

### Workflow Git

- **Branches** : `main` = prod, `dev` = branche de travail. On commite sur `dev` ; on ne commite ni ne pousse jamais directement sur `main`.
- **PR `dev` → `main` régulières** : dès qu'un incrément est démontrable (pas de PR géante en fin de nuit). La PR lance `ci.yml` (tests, images, Trivy vulnérabilités + licences) ; on merge quand elle est verte, et le merge déploie sur Phobos (`deploy.yml`). Après le merge, `dev` repart de `main` (`git pull origin main` sur `dev`) pour ne pas diverger.
- **Merge** : *merge commit* (pas de squash), pour que `dev` et `main` gardent un historique commun et que les PR suivantes ne montrent que le nouveau.
- Une branche `feat/<nom>` depuis `dev` seulement pour une expérience risquée qu'on veut pouvoir jeter.
- **Commits atomiques** : un commit = un changement cohérent, qui se relit seul.
- **Messages de commit en anglais**, concis mais clairs. Un sujet à l'impératif qui dit ce que fait le commit ; une description uniquement quand le *pourquoi* ne se lit pas dans le diff. Ni message télégraphique (`fix`, `update`), ni paragraphe qui paraphrase le diff.
- **Autorisation** : Claude ne commit, ne push ni n'ouvre de PR sans demande explicite, et ne merge **jamais** une PR (le merge déploie : c'est ma décision).
- **Aucune attribution à Claude** : pas de trailer `Co-Authored-By`, ni de mention « Generated with Claude Code », dans les commits comme dans les PR.
- **Si le déploiement casse** : corriger vers l'avant (commit sur `dev`, nouvelle PR) ; retour arrière d'urgence : relancer `deploy.yml` (*Run workflow*) sur un commit précédent de `main`.

### Base de données (EF Core + PostgreSQL)

- **Un seul `DbContext`** (`AppDbContext`), enregistré par DI. Jamais instancié à la main.
- **Projections ciblées** (`Select` vers un DTO) et `AsNoTracking()` en lecture.
- **N+1** : batcher plutôt qu'une requête par itération.
- **Pas de SQL brut** sauf agrégat qui l'exige ; dans ce cas `FromSql` interpolé paramétré, jamais de concaténation.
- **Migrations** : `dotnet ef migrations add <Name> --project Api` après chaque changement du modèle, committées avec lui. Appliquées au démarrage de l'API (`MigrateAsync` avec retry). Ne jamais éditer une migration déjà déployée : en ajouter une.
- **Index** sur les colonnes filtrées ou triées d'une table qui grossit.
- **Renommer l'app = nouvelle base vide** (nouveau volume) : le faire tôt.

### Svelte 5 / SvelteKit 3

- **Runes uniquement** : `$state`, `$derived`, `$effect`, `$props()` ; événements en attributs (`onclick`). Pas de `export let`, de `$:` ni d'`on:click` : beaucoup de tutos et de suggestions générées utilisent encore l'ancienne syntaxe, la refuser.
- **`$effect` seulement pour un vrai effet de bord**, avec sa fonction de nettoyage. Une valeur calculée passe par `$derived`.
- **SvelteKit 3** : la config vit dans `vite.config.ts` (options de `sveltekit()`), il n'y a pas de `svelte.config.js`. Les imports internes passent par l'import map `#lib/...` **avec l'extension** (`#lib/api.ts`, `#lib/components/Card.svelte`) ; `$lib` n'existe plus.
- **Un seul client HTTP** (`lib/api.ts`) : une page n'appelle jamais `fetch` directement.
- **`adapter-node`** : SSR disponible. Les appels à l'API se font depuis le navigateur (`onMount`) ou, côté serveur, vers l'URL interne de l'API (à ajouter en variable d'environnement le jour où on en a besoin).

### Déploiement

- **Images épinglées par digest, toujours** : chaque image tierce (`FROM`, `image:` de compose, `Image=` des quadlets, Trivy) est référencée par le `sha256` de son **index multi-arch**, jamais par un tag mobile (`latest`, `24-alpine`, `2`...). Le tag **exact** (`node:24.22.3-alpine3.24`) est noté en commentaire juste au-dessus. Référence en **digest seul** (`image@sha256:...`) : podman/buildah refusent tag + digest ensemble. Pas de ligne `# syntax=` dans les Containerfile (elle tire un frontend BuildKit par tag). Une image utilisée deux fois dans un Containerfile passe par un `ARG` (`NODE_IMAGE`).
- **Mettre à jour une image** (CVE corrigée, nouvelle version) : choisir le nouveau tag exact, relever son digest (`docker buildx imagetools inspect <image:tag>`), remplacer digest **et** commentaire partout où l'image apparaît (`grep -rn "<ancien digest>"`), puis relancer tests et scan.
- **Images de l'app** : publiées sur GHCR avec le seul tag SHA du commit. `:latest` n'existe que sur Phobos, posé par `itherys-app-deploy` sur l'image du commit déployé ; les quadlets le référencent, il n'est jamais tiré.
- **Conteneurs non-root, sans privilèges** : chaque conteneur tourne avec un utilisateur non-root, fixé dans l'image (`USER`) ou forcé au lancement (`user:` / `User=`) : API `$APP_UID` (1654), front `node` (1000), Postgres `70:70` (pas de phase root dans l'entrypoint). Tous avec `cap_drop: ALL` et `no-new-privileges` (compose : ancre `x-hardening` ; quadlets : `DropCapability=ALL`, `NoNewPrivileges=true`, plus `ReadOnly=true`). **Exception** : PostgreSQL sur Phobos n'a pas `NoNewPrivileges` (sur Debian 13, il bloque les signaux entre ses processus et le démarrage reste suspendu). Un nouveau service suit la même règle ; un service qui ne démarre pas sans root se remplace, il ne passe pas en root.
- **Images** : multi-stage, image finale minimale (Alpine). Les tests sont une cible de build (`--target test`), pas une étape à part. L'image du front n'embarque ni npm, ni corepack, ni yarn (inutiles à l'exécution, et source des CVE de l'image de base).
- **Scan des vulnérabilités** (CI) : bloquant sur HIGH et CRITICAL **corrigeables** (`--ignore-unfixed`). Corriger d'abord (mise à jour du paquet ou de l'image de base, retrait de ce qui ne sert pas) ; en dernier recours, une ligne dans `.trivyignore` à la racine avec un commentaire qui justifie et une date de réexamen.
- **Scan des licences** (CI) : dépendances NuGet (via `packages.lock.json` + `.nuspec` restaurés) et npm **dev comprises** (avec SvelteKit tout est en `devDependencies`, mais une partie est embarquée dans le bundle). Toute licence hors de la liste blanche, ou non reconnue, fait échouer la PR.
- **Nouvelle dépendance NuGet** : `dotnet add package` met à jour `packages.lock.json`, à committer avec le `.csproj` (la CI et l'image restaurent en `--locked-mode`).
- **Phobos** : Podman 5.4 en root, unités dans `/etc/containers/systemd/` (`WantedBy=multi-user.target`), chaque service avec healthcheck et `Notify=healthy`. Pas de reverse proxy à nous : NPM route (voir `deploy/quadlet/README.md`). Le runner GitHub tourne sous `runner-itherys-app`, qui ne peut lancer en root que `itherys-app-deploy`.
- **Quadlets** : modifier les fichiers de `deploy/quadlet/` puis les réinstaller sur Phobos (étapes du README), jamais les éditer sur place. `deploy.sh` modifié = réinstaller `/usr/local/sbin/itherys-app-deploy`.
- **Un nouveau service** (cache, worker...) : un `.container` sur `itherys-app.network`, le même service dans `compose.yaml` si utile en local, et son unité dans `SERVICES` de `deploy.sh` s'il utilise une image de l'app.
- **Secrets** : secrets Podman créés par `create-secrets.sh` (rejouable, n'écrase jamais), injectés par `Secret=...` ; jamais dans un fichier versionné.

### Pièges Windows / PowerShell

- **Scripts `.ps1` : encodage UTF-8 avec BOM obligatoire.** Windows PowerShell 5.1 lit un `.ps1` sans BOM en ANSI : les accents deviennent du mojibake et cassent le parsing.
- **Ne jamais faire un remplacement de masse avec `Get-Content` / `Set-Content`.** Ils lisent l'UTF-8 sans BOM comme de l'ANSI et réécrivent le mojibake en dur. Utiliser l'outil d'édition, ou `[System.IO.File]::ReadAllText` / `WriteAllText` en UTF-8 explicite. Détection : `Select-String -Pattern 'Ã.|â€'`.
- **Fins de ligne** : `.gitattributes` force LF pour les scripts shell et tout `deploy/quadlet/`. Ils doivent arriver en LF sur Phobos.
- **Git Bash convertit les chemins** commençant par `/` passés à `docker run` : préfixer par `MSYS_NO_PATHCONV=1`.
- **Ports locaux déjà pris** par d'autres projets (5432, 5433) : `DB_PORT=5439 docker compose up`.

## Conventions de nommage

- **C#** : PascalCase pour les types, méthodes et propriétés ; camelCase pour les variables locales et paramètres ; `_camelCase` pour les champs privés. **TypeScript** : camelCase pour les variables et fonctions, PascalCase pour les types. **SQL** : noms générés par EF (PascalCase), on ne les change pas en cours de nuit.
- **Identifiants en anglais** — voir « Langue ».
- **Fichiers** : composants Svelte en `PascalCase.svelte`, modules TS de `lib/` en `kebab-case.ts`, routes SvelteKit en kebab-case, un dossier par feature dans `Api/Features/`.

## Langue

- **Identifiants de code en anglais** — noms de fonctions, de méthodes, de variables, de paramètres, de propriétés. Sans exception.
- **Classes et types : anglais par défaut.** Le français n'est toléré que pour un concept métier du sujet sans équivalent anglais juste. Dans le doute, anglais.
- **Commentaires en français**, en texte simple : ASCII de préférence, jamais d'emoji, de cadres ni d'ASCII-art dans le code.
- **Contenu, UI et données métier en français** (sauf si le sujet impose une autre langue).
- **Messages de commit en anglais** (voir « Workflow Git »).
