# Audit GreenSkill de MemoRAMa

Rapport produit avec le skill [`greenskill`](../.claude/skills/greenskill/SKILL.md) (dans Claude Code : `/greenskill`),
qui suit la [checklist](../.claude/skills/greenskill/checklist.md) couche par couche. Dernier passage : 4 décembre 2026.

## État des lieux

| Mesure | Valeur |
|---|---|
| Image conteneur (`FROM scratch`), à télécharger | 1,16 Mo, 1,70 Mo avec le serveur MCP |
| Front embarqué | 1 066 Ko bruts, 394 Ko envoyés (gzip niveau 9, précompressé au build) |
| Plus gros fichier du front (three.js, chargé seulement si la 3D démarre) | 743 Ko bruts, 185 Ko envoyés |
| Réponse MCP `list_cells` (34 cases) | 5 797 octets |

## Corrections

| Constat | Où | Correctif | Avant → après |
|---|---|---|---|
| B3 / M1. Réponses MCP indentées : chaque espace est un token que le modèle relit, à chaque appel | `backend/src/mcp.rs`, `to_json` | JSON compact | `list_cells` : 5 797 → 4 308 octets (−26 %) |
| F5. Anticrénelage du canvas inutile : `EffectComposer` rend la scène dans ses propres cibles, sans multi-échantillonnage (three.js 0.187) | `RamScene.svelte`, création du renderer | `antialias: false` | un tampon de 4 échantillons couleur et profondeur en moins, environ 56 Mo de mémoire GPU pour un canvas de 1920×911 (estimation) ; rendu identique, vérifié à l'écran |
| F6. GPU dédié demandé : sur un portable à deux GPU, il reste allumé tant que la page est ouverte | `RamScene.svelte`, création du renderer | `powerPreference: 'low-power'` | contexte WebGL vérifié : `"powerPreference":"low-power"` |

## Déjà sobre (vérifié, rien à changer)

- **F1** : la scène 3D est rendue à la demande ; la boucle d'animation ne tourne que pendant le trajet de la caméra.
- **F2, F3** : aucun `setInterval` ni `setTimeout` dans le front, aucune animation CSS infinie.
- **F4** : `prefers-reduced-motion` coupe la 3D et les effets de décodage.
- **F7, F8** : densité de pixels plafonnée à 2 ; mesures au redimensionnement (`ResizeObserver`), jamais à chaque image.
- **C1 à C5** : three.js en `import()` dynamique, polices woff2, aucun asset statique lourd, front précompressé en gzip
  et servi tel quel, cache `immutable` d'un an sur `_app/immutable/`.
- **B1, B6** : hachage Argon2 et sauvegarde du fichier de données hors du runtime async (`spawn_blocking`) ;
  balayage des TTL toutes les 60 s pour une durée de vie d'une heure au minimum.
- **M2** : les outils MCP filtrent (salle, époque, zone) et cherchent par mots-clés : l'IA ne lit pas toute la
  collection pour une question précise.
- **K1 à K3** : image `scratch` avec le seul binaire, profil de compilation réglé pour la taille, `cancel-in-progress`
  sur les workflows de PR.

## Laissé volontairement

- **K4. Travail en double en CI.** Chaque PR construit l'image deux fois (Build & scan du template ContainerMaxxing,
  puis le test hors ligne), et les tests tournent trois fois (`checks.yml`, puis dans chaque build de l'image).
  Environ 5 minutes de runner en trop par PR. Mutualiser demande de modifier le template partagé, épinglé par SHA :
  à reprendre après la nuit.
- **Réponses de l'API non compressées.** `/api/cells` pèse environ 5 Ko : une couche de compression ajouterait une
  dépendance et du calcul à chaque requête pour quelques Ko.
- **Bloom.** Plusieurs passes de flou par image, mais seulement quand une image est rendue, donc rarement.
