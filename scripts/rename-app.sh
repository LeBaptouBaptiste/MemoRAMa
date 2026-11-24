#!/usr/bin/env bash
# Renomme l'app partout dans le depot (fichiers deploy/quadlet/ et contenus) : bash scripts/rename-app.sh <nouveau-nom>
# Se met a jour lui-meme : relancable pour un nouveau renommage. Voir README, « Renommer l'app », pour Phobos.
set -euo pipefail

readonly OLD=itherys-app
readonly NEW=${1:-}

if [[ ! $NEW =~ ^[a-z][a-z0-9-]{1,30}$ ]]; then
  echo "Usage : $0 <nouveau-nom>   (minuscules, chiffres, tirets ; 2 a 31 caracteres)" >&2
  exit 2
fi

cd "$(git rev-parse --show-toplevel)"
for file in deploy/quadlet/"$OLD"*; do
  git mv "$file" "${file/$OLD/$NEW}"
done
git grep -lz -e "$OLD" | xargs -0 sed -i "s/$OLD/$NEW/g"
echo "Renomme : $OLD -> $NEW. Verifier avec git diff, puis committer."
