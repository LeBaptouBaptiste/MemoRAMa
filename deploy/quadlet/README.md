# Déploiement sur Phobos (Podman Quadlet)

Podman 5.4 en root, unités dans `/etc/containers/systemd/`, `WantedBy=multi-user.target`. TLS et routage : NPM (conteneur `proxyweb_app`, réseau podman `proxyweb`).

| Fichier | Rôle |
|---|---|
| `itherys-app.network` | Réseau interne (API et PostgreSQL), sans sortie, invisible depuis NPM |
| `itherys-app-db.volume`, `itherys-app-db.container` | PostgreSQL en uid 70, données dans le volume `itherys-app-db` |
| `itherys-app-api.container` | API (migrations EF au démarrage), sur le réseau interne et `proxyweb` (IP fixe) |
| `itherys-app-web.container` | Front SvelteKit (adapter-node), sur `proxyweb` seulement |
| `itherys-app.env` | Config non secrète : `ASPNETCORE_ENVIRONMENT`, `APP_NAME`, `ORIGIN` (URL publique) |
| `create-secrets.sh` | Crée les secrets Podman (une fois) |
| `deploy.sh` | Installé en `/usr/local/sbin/itherys-app-deploy` : seule commande root du runner |

Tous les conteneurs tournent sans root, en lecture seule, sans capability. Un service n'est « démarré » qu'une fois son healthcheck au vert (`Notify=healthy`) : un déploiement cassé fait échouer `systemctl`, donc le job.

## Routes NPM

Proxy host sur le domaine de l'app, Websockets activés :

| Chemin | Cible |
|---|---|
| `/` (destination principale) | `itherys-app-web:3000` |
| custom location `/api` | `172.22.200.11:8080` |
| custom location `/health` | `172.22.200.11:8080` |

NPM résout le nom des *custom locations* une seule fois, au chargement de sa config : d'où l'IP fixe de l'API (`172.22.200.11`, `fd00:beef:cafe::200:11`). Sans elle, chaque redéploiement change l'IP et `/api` répond 502. En cas de 502 sur l'API seule, ouvrir l'hôte dans NPM et cliquer **Save**.

## Installation (une fois)

1. **Domaine** : renseigner `ORIGIN` dans `itherys-app.env` (commit, puis copie ci-dessous).
2. **Copier** depuis le poste de dev :
   ```bash
   ssh phobos 'mkdir -p ~/itherys-app-quadlet'
   scp deploy/quadlet/itherys-app* deploy/quadlet/create-secrets.sh deploy/quadlet/deploy.sh phobos:~/itherys-app-quadlet/
   ```
3. **Secrets** (rejouable, n'écrase jamais) : `sudo bash ~/itherys-app-quadlet/create-secrets.sh`
4. **Unités et commande de déploiement** :
   ```bash
   sudo install -m 0644 ~/itherys-app-quadlet/itherys-app* /etc/containers/systemd/
   sudo install -D -o root -g root -m 0755 ~/itherys-app-quadlet/deploy.sh /usr/local/sbin/itherys-app-deploy
   rm -rf ~/itherys-app-quadlet
   sudo systemctl daemon-reload
   sudo /usr/libexec/podman/quadlet -dryrun > /dev/null && echo "Quadlet OK"
   ```
5. **Runner GitHub** : utilisateur dédié sans droits, qui ne peut lancer en root que `itherys-app-deploy` :
   ```bash
   sudo useradd --create-home --shell /bin/bash runner-itherys-app
   echo 'runner-itherys-app ALL=(root) NOPASSWD: /usr/local/sbin/itherys-app-deploy' | sudo tee /etc/sudoers.d/itherys-app-deploy > /dev/null
   sudo chmod 0440 /etc/sudoers.d/itherys-app-deploy
   sudo visudo -cf /etc/sudoers.d/itherys-app-deploy
   ```
   GitHub : **Settings > Actions > Runners > New self-hosted runner**, Linux x64. Lancer les commandes de téléchargement en tant que `runner-itherys-app` (`sudo -iu runner-itherys-app`), puis :
   ```bash
   ./config.sh --url https://github.com/LeBaptouBaptiste/NuitInfo2026 --token <jeton> \
     --name phobos-itherys-app --labels phobos-itherys-app --unattended
   exit
   cd /home/runner-itherys-app/actions-runner && sudo ./svc.sh install runner-itherys-app && sudo ./svc.sh start
   ```
   Le runner doit apparaître « Idle ».
6. **Premier déploiement** : merge sur `main` (ou **Actions > Deploy > Run workflow**).

## Exploitation

`itherys-app-deploy <sha> <acteur>` (lancé par `deploy.yml`, `GITHUB_TOKEN` sur l'entrée standard) : login GHCR dans un authfile temporaire, pull des images `:<sha>`, retag `:latest`, `systemctl restart` API + web. En échec, les anciennes images reprennent `:latest` et les services redémarrent dessus ; en succès, l'ancienne version est supprimée.

| Besoin | Commande |
|---|---|
| État | `systemctl status 'itherys-app*'` ; `sudo podman ps --filter name=itherys-app` |
| Logs | `journalctl -u itherys-app-api -f` (idem `-db`, `-web`) |
| Santé | `curl -fsS https://<domaine>/health` (attendu : `Healthy`) |
| Console SQL | `sudo podman exec -it itherys-app-db psql -U app` |
| Retour arrière | **Actions > Deploy > Run workflow** sur un commit précédent de `main` |

**PostgreSQL sans `NoNewPrivileges`** : sur Debian 13, l'option bloque les signaux entre ses processus et il reste suspendu au démarrage. Il garde la lecture seule, l'uid 70 et aucune capability.

**Conteneur fantôme** : après un timeout, Podman peut laisser un conteneur arrêté qui tient le volume. Vérifier (`sudo podman ps -a`), `sudo podman rm -f <id>`, relancer.
