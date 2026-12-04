// Donnees persistantes (comptes et cases RAM) : gardees en memoire, sauvegardees en JSON dans
// DATA_DIR apres chaque changement. Ecriture atomique (fichier temporaire puis renommage).
use std::{
    collections::{BTreeMap, BTreeSet, HashMap},
    fs, io,
    path::{Path, PathBuf},
    sync::{Mutex, MutexGuard, PoisonError},
};

use serde::{Deserialize, Serialize};
use tokio::sync::Mutex as AsyncMutex;

use crate::{cells::rom::Room, problem::Problem};

const DATA_FILE: &str = "memorama.json";

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct User {
    pub password_hash: String,
    pub admin: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RamCell {
    pub owner: String,
    pub title: String,
    pub year: u16,
    pub room: Room,
    pub summary: String,
    pub expires_at_s: u64,
    pub reported_by: BTreeSet<String>,
}

#[derive(Debug, Default, Clone, Serialize, Deserialize)]
pub struct Data {
    pub users: HashMap<String, User>,
    /// Cases RAM occupees, par adresse.
    pub cells: BTreeMap<u8, RamCell>,
}

impl Data {
    pub fn cells_of(&self, owner: &str) -> usize {
        self.cells
            .values()
            .filter(|cell| cell.owner == owner)
            .count()
    }

    pub fn has_expired(&self, now_s: u64) -> bool {
        self.cells.values().any(|cell| cell.expires_at_s <= now_s)
    }

    /// Libere les cases expirees et renvoie leur nombre.
    pub fn sweep(&mut self, now_s: u64) -> usize {
        let before = self.cells.len();
        self.cells.retain(|_, cell| cell.expires_at_s > now_s);
        before - self.cells.len()
    }
}

pub struct Store {
    data: Mutex<Data>,
    file: Option<PathBuf>,
    // Serialise les sauvegardes : un instantane plus ancien n'ecrase jamais un plus recent
    writer: AsyncMutex<()>,
}

impl Store {
    pub fn in_memory() -> Self {
        Self::with(Data::default(), None)
    }

    pub fn open(dir: &Path) -> io::Result<Self> {
        fs::create_dir_all(dir)?;
        let file = dir.join(DATA_FILE);
        let data = match fs::read(&file) {
            Ok(bytes) => serde_json::from_slice(&bytes)?,
            Err(error) if error.kind() == io::ErrorKind::NotFound => Data::default(),
            Err(error) => return Err(error),
        };
        Ok(Self::with(data, Some(file)))
    }

    fn with(data: Data, file: Option<PathBuf>) -> Self {
        Self {
            data: Mutex::new(data),
            file,
            writer: AsyncMutex::new(()),
        }
    }

    /// Lecture : ne jamais garder le verrou a travers un `.await`.
    pub fn read(&self) -> MutexGuard<'_, Data> {
        self.data.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Applique un changement ; s'il reussit, sauvegarde l'instantane hors du verrou.
    pub async fn update<T>(
        &self,
        change: impl FnOnce(&mut Data) -> Result<T, Problem>,
    ) -> Result<T, Problem> {
        let _writer = self.writer.lock().await;
        let (result, snapshot) = {
            let mut data = self.read();
            let result = change(&mut data)?;
            (result, self.file.as_ref().map(|_| data.clone()))
        };
        if let (Some(file), Some(snapshot)) = (self.file.clone(), snapshot) {
            tokio::task::spawn_blocking(move || save(&file, &snapshot))
                .await
                .map_err(Problem::internal)?
                .map_err(Problem::internal)?;
        }
        Ok(result)
    }
}

fn save(file: &Path, data: &Data) -> io::Result<()> {
    let temporary = file.with_extension("json.tmp");
    fs::write(&temporary, serde_json::to_vec(data)?)?;
    fs::rename(temporary, file)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cell(owner: &str, expires_at_s: u64) -> RamCell {
        RamCell {
            owner: owner.into(),
            title: "Titre".into(),
            year: 2030,
            room: Room::Energy,
            summary: "Resume de test.".into(),
            expires_at_s,
            reported_by: BTreeSet::new(),
        }
    }

    #[test]
    fn sweep_frees_only_expired_cells() {
        let mut data = Data::default();
        data.cells.insert(0x40, cell("ada", 100));
        data.cells.insert(0x41, cell("ada", 200));
        assert!(data.has_expired(100));
        assert_eq!(data.sweep(100), 1);
        assert_eq!(data.cells.keys().copied().collect::<Vec<_>>(), [0x41]);
        assert!(!data.has_expired(100));
    }

    #[test]
    fn counts_cells_per_owner() {
        let mut data = Data::default();
        data.cells.insert(0x40, cell("ada", 100));
        data.cells.insert(0x41, cell("alan", 100));
        data.cells.insert(0x42, cell("ada", 100));
        assert_eq!(data.cells_of("ada"), 2);
        assert_eq!(data.cells_of("grace"), 0);
    }

    #[tokio::test]
    async fn persists_and_reloads_from_disk() {
        let dir = std::env::temp_dir().join(format!("memorama-store-{}", std::process::id()));
        let store = Store::open(&dir).unwrap();
        store
            .update(|data| {
                data.cells.insert(0x40, cell("ada", 100));
                Ok(())
            })
            .await
            .unwrap();
        let reloaded = Store::open(&dir).unwrap();
        assert_eq!(reloaded.read().cells_of("ada"), 1);
        fs::remove_dir_all(dir).unwrap();
    }

    #[tokio::test]
    async fn failed_change_returns_its_problem() {
        let store = Store::in_memory();
        let result: Result<(), Problem> = store.update(|_| Err(Problem::conflict("non"))).await;
        assert!(result.is_err());
        assert!(store.read().cells.is_empty());
    }
}
