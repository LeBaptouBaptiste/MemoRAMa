---
name: greenskill
description: Audit énergétique de MemoRAMa (front SvelteKit et three.js, back Rust/Axum, serveur MCP, image conteneur, CI). Détecte le code énergivore avec des motifs vérifiables, chiffre l'impact, corrige une cause par commit et prouve le gain avant/après. À utiliser pour un audit GreenIT ou de sobriété, quand on parle de code énergivore ou de GreenSkill, et avant une PR qui touche le rendu 3D, une boucle, un timer, un appel réseau, une réponse d'API ou de MCP, l'image ou la CI.
---

# GreenSkill : traquer le code énergivore

Le code le plus sobre est celui qui ne tourne pas. On cherche d'abord ce qui s'exécute **sans que personne ne
regarde** (boucles, timers, sondages), puis ce qui s'exécute **à chaque interaction ou requête** (taille des réponses,
travail répété), enfin ce qui s'exécute **à chaque build** (CI, image).

## Règles

- Ne jamais gagner de l'énergie au prix de l'accessibilité, de la sécurité ou d'un test : on retire du travail
  inutile, pas un garde-fou.
- Mesurer avant et après chaque correction : octets, images rendues, minutes de CI, requêtes. Sans mesure, c'est une
  recommandation, pas une correction.
- Une cause par commit, message en anglais sur une ligne (règles git du `CLAUDE.md`).
- Ne jamais modifier `.github/workflows/appeler-tps-challenge.yml` (règlement du défi Toyota).
- Un motif trouvé n'est pas un défaut tant qu'on n'a pas lu le code autour : un `requestAnimationFrame` qui s'arrête
  seul est sain. Écarter ce qui est déjà sobre, en le disant.

## Méthode

1. **État des lieux chiffré**. Garder les chiffres pour le rapport.
   - Front : `cd frontend && npm run build && npm run compress`, puis la taille de `build/` et du plus gros chunk JS.
   - Image : `MSYS_NO_PATHCONV=1 sh scripts/offline-test.sh` affiche sa taille et son budget.
   - MCP : taille de la réponse de `list_cells` (requête dans [checklist.md](checklist.md), section IA).
   - CI : durée des jobs d'une PR récente (`gh pr checks <numéro>`).
2. **Détection**. Dérouler [checklist.md](checklist.md) couche par couche. Chaque entrée donne le motif à chercher
   (outil Grep, regex), ce qu'il coûte et le correctif type. Noter chaque occurrence en `fichier:ligne`.
3. **Tri**. Impact = coût unitaire × fréquence. Ordre : en continu (boucle, timer, rendu) > par interaction ou
   requête > par build.
4. **Correction**. Du plus fort impact au plus faible, une cause par commit, en suivant le correctif type. La logique
   pure du front va dans `lib/*.ts`, avec son test Vitest.
5. **Vérification**. `cargo clippy --all-targets -- -D warnings && cargo test`, `npm run check && npm run coverage`,
   `scripts/offline-test.sh`, puis refaire la mesure de l'étape 1.
6. **Rapport**. Mettre à jour [docs/greenskill.md](../../../docs/greenskill.md) : constat, correctif, mesure avant et
   après ; ce qui est déjà sobre ; ce qui est volontairement laissé, avec la raison.
