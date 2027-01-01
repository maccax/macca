//! Le contenu envoyé aux joueurs, côté serveur : [`ServerContent`] le prépare sur un fil à part, chaque préparation
//! servant toutes les demandes arrivées avant elle. Une marque dans la file du joueur retient ce qui suit jusqu'à ce
//! que son contenu soit prêt : une ressource redémarrée l'est sur ses nouveaux fichiers, jamais sur les anciens.

use std::collections::HashSet;
use std::fs::File;
use std::sync::{Arc, Condvar, Mutex, MutexGuard, OnceLock};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use macca_content::{Creations, Hash, Shipping, Preparation};
use macca_resources::scriptings::Catalog;
use tokio::sync::watch;

/// Le côté serveur du contenu : les préparations, faites sur leur fil, et la dernière prête.
pub struct ServerContent {
    internal: Arc<Internal>,
    thread: Mutex<Option<JoinHandle<()>>>,
    /// Les objets déjà relus et vérifiés ([`ServerContent::open`]).
    known: Mutex<HashSet<Hash>>,
}

const KNOWN_MAX: usize = 1 << 17;

struct Internal {
    shipping: Arc<Shipping>,
    requests: Mutex<Requests>,
    signal: Condvar,
    published: watch::Sender<Published>,
    /// Les créations signées de ce serveur, une fois données ([`ServerContent::follow_creations`]).
    creations: OnceLock<Arc<Creations>>,
}

struct Requests {
    /// Le numéro de la dernière demande.
    generation: u64,
    /// Les ressources qui tournent, dans l'ordre de leur démarrage : ce que les joueurs reçoivent.
    active_resources: Vec<String>,
    catalog: Arc<Catalog>,
    /// La demande après laquelle le cache se range (la fin du démarrage du serveur).
    cleanup: Option<u64>,
    /// La demande de la fin du démarrage.
    startup: Option<u64>,
    stop: bool,
    /// Le fil des préparations attend : un essai choisit quand il finit.
    #[cfg(test)]
    held: bool,
}

/// Ce que le fil des préparations a publié.
#[derive(Clone, Default)]
pub(crate) struct Published {
    /// La dernière demande traitée (préparée, ou en échec).
    pub generation: u64,
    /// La dernière préparation réussie.
    pub preparation: Option<Arc<Preparation>>,
    /// La demande de la fin du démarrage est traitée : un contenu complet peut se remettre.
    pub started: bool,
}

impl ServerContent {
    /// Lance le fil des préparations, pour l'expédition de ce serveur et son catalogue (celui que lit sa couche).
    pub fn launch(shipping: Arc<Shipping>, catalog: Arc<Catalog>) -> Result<Arc<ServerContent>, String> {
        let (published, _) = watch::channel(Published::default());
        let requests =
            Requests { generation: 0, active_resources: Vec::new(), catalog, cleanup: None, startup: None, stop: false, #[cfg(test)] held: false };
        let internal = Arc::new(Internal { shipping, requests: Mutex::new(requests), signal: Condvar::new(), published, creations: OnceLock::new() });
        let for_thread = internal.clone();
        let thread = std::thread::Builder::new()
            .name("macca-contenu".into())
            .spawn(move || work(&for_thread))
            .map_err(|e| format!("cannot start the resource preparation thread: {e}"))?;
        Ok(Arc::new(ServerContent { internal, thread: Mutex::new(Some(thread)), known: Mutex::default() }))
    }

    fn requests(&self) -> MutexGuard<'_, Requests> {
        self.internal.requests.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Une demande de plus : `change` dit ce qui change. Rend son numéro.
    fn request(&self, change: impl FnOnce(&mut Requests)) -> u64 {
        let mut d = self.requests();
        change(&mut d);
        d.generation += 1;
        let g = d.generation;
        drop(d);
        self.internal.signal.notify_one();
        g
    }

    #[cfg(test)]
    pub(crate) fn hold(&self, on: bool) {
        self.requests().held = on;
        self.internal.signal.notify_one();
    }

    /// La clé publique qui signe les manifestes : celle du serveur, que les joueurs épinglent.
    pub fn public_key(&self) -> [u8; 32] {
        self.internal.shipping.key().public()
    }

    /// Le catalogue de la couche a changé (`refresh`) : les préparations suivantes le prennent.
    pub fn change_catalog(&self, catalog: Arc<Catalog>) {
        self.request(|d| d.catalog = catalog);
    }

    /// Les ressources de `server.cfg` ont démarré : une préparation de plus, puis le ménage du cache (les objets que
    /// plus rien ne cite).
    pub fn finished_startup(&self) {
        let mut d = self.requests();
        d.generation += 1;
        d.cleanup = Some(d.generation);
        d.startup = Some(d.generation);
        drop(d);
        self.internal.signal.notify_one();
    }

    /// Après chaque préparation, la console dit ce qui a changé dans les créations signées.
    pub fn follow_creations(&self, creations: Creations) {
        let _ = self.internal.creations.set(Arc::new(creations));
    }

    /// La commande `creations` : celles que ce serveur connaît, ou `accept <ressource>`.
    pub fn creations(&self, words: &str) -> Vec<String> {
        let Some(creations) = self.internal.creations.get() else { return Vec::new() };
        let mut words = words.split_whitespace();
        match (words.next(), words.next()) {
            (Some("accept"), Some(name)) => {
                let catalog = self.requests().catalog.clone();
                vec![creations.accept(&catalog, name)]
            }
            (None, _) => Some(creations.lines()).filter(|l| !l.is_empty()).unwrap_or_else(|| vec![macca_locales::say("creation_none", &[])]),
            _ => vec![macca_locales::say("creation_usage", &[])],
        }
    }

    /// La dernière préparation réussie (pour les essais et le relevé).
    pub fn last(&self) -> Option<Arc<Preparation>> {
        self.internal.published.borrow().preparation.clone()
    }

    /// Arrête le fil des préparations (une préparation en cours finit d'abord).
    pub fn stop(&self) {
        self.requests().stop = true;
        self.internal.signal.notify_one();
        let thread = self.thread.lock().unwrap_or_else(|e| e.into_inner()).take();
        if let Some(thread) = thread {
            let _ = thread.join();
        }
    }

    /// Une ressource démarre, sans connexion du jeu pour le dire : les essais du port web.
    #[doc(hidden)]
    pub fn start_resource(&self, name: &str) {
        self.started(name);
    }

    /// Une ressource démarre : elle est envoyée aux joueurs. Rend le numéro de la demande.
    pub(crate) fn started(&self, name: &str) -> u64 {
        self.request(|d| {
            if !d.active_resources.iter().any(|n| n == name) {
                d.active_resources.push(name.to_owned());
            }
        })
    }

    /// Une ressource s'arrête : la préparation suivante ne l'envoie plus. Pas de préparation pour autant (un arrêt ne
    /// demande rien de neuf aux joueurs, et l'arrêt du serveur en ferait une par ressource).
    pub(crate) fn stopped(&self, name: &str) {
        self.requests().active_resources.retain(|n| n != name);
    }

    /// Le numéro de la dernière demande : ce qu'un démarrage chez un joueur attend.
    pub(crate) fn generation(&self) -> u64 {
        self.requests().generation
    }

    /// Un objet de cette préparation, pour qui télécharge avant d'entrer : relu en entier la première fois, une reprise en son milieu ne le relit pas. Abîmé dans le cache, il est refait : la
    /// demande suivante le trouvera. `None` : il n'en est pas. Hors d'un fil du réseau : il lit le disque.
    pub fn open(&self, p: &Preparation, hash: &Hash) -> Option<Result<(File, u64), String>> {
        let known = || self.known.lock().unwrap_or_else(|e| e.into_inner());
        if known().contains(hash) {
            return Some(p.open_known(hash)?.map_err(|e| e.to_string()));
        }
        let open = p.open_object(hash)?;
        if open.is_err() {
            self.repair(hash);
            return Some(open);
        }
        let mut known = known();
        if known.len() >= KNOWN_MAX {
            known.clear();
        }
        known.insert(*hash);
        Some(open)
    }

    pub(crate) fn subscribe(&self) -> watch::Receiver<Published> {
        self.internal.published.subscribe()
    }

    /// Un objet du cache trouvé abîmé à l'envoi : retiré, puis refait à l'identique par une nouvelle préparation. Hors
    /// d'un fil du réseau : il attend une préparation en cours.
    pub fn repair(&self, hash: &Hash) {
        self.internal.shipping.forget_object(hash);
        self.request(|_| {});
    }
}

impl Drop for ServerContent {
    fn drop(&mut self) {
        self.stop();
    }
}

/// La préparation qui sert la demande `generation`, ou une plus récente ; `None` : aucune préparation n'a réussi.
/// `complete` : attendre aussi la fin du démarrage du serveur (le premier contenu d'un joueur).
pub(crate) async fn wait(
    subscriber: &mut watch::Receiver<Published>,
    generation: u64,
    complete: bool,
) -> Option<Arc<Preparation>> {
    let generation = generation.max(1);
    let published = subscriber.wait_for(|p| p.generation >= generation && (p.started || !complete)).await.ok()?;
    published.preparation.clone()
}

/// Une préparation longue se dit : au premier démarrage d'un serveur qui a des gigaoctets de fichiers, les joueurs attendent, et son créateur doit savoir pourquoi.
const TELL_EVERY: Duration = Duration::from_secs(10);

fn prepare_and_tell(shipping: &Shipping, catalog: &Catalog, names: &[String]) -> Result<Preparation, String> {
    let (start, (done, ended)) = (Instant::now(), std::sync::mpsc::channel::<()>());
    std::thread::scope(|s| {
        s.spawn(move || {
            while let Err(std::sync::mpsc::RecvTimeoutError::Timeout) = ended.recv_timeout(TELL_EVERY) {
                let [read, ready] = shipping.progress().map(|n| n >> 20);
                tracing::info!("{}", macca_locales::say("content_preparing", &[&start.elapsed().as_secs(), &read, &ready]));
            }
        });
        let prepared = shipping.prepare(catalog, names);
        drop(done);
        prepared
    })
}

/// Le fil des préparations : une à la fois, pour la dernière demande.
fn work(i: &Internal) {
    let mut done = 0u64;
    let mut told_notes: Vec<String> = Vec::new();
    loop {
        let (generation, active_resources, catalog, cleanup, started) = {
            let mut d = i.requests.lock().unwrap_or_else(|e| e.into_inner());
            loop {
                let idle = d.generation == done;
                #[cfg(test)]
                let idle = idle || d.held;
                if d.stop || !idle {
                    break;
                }
                d = i.signal.wait(d).unwrap_or_else(|e| e.into_inner());
            }
            if d.stop {
                return;
            }
            let cleanup = d.cleanup.is_some_and(|m| m <= d.generation);
            if cleanup {
                d.cleanup = None;
            }
            let started = d.startup.is_some_and(|g| g <= d.generation);
            (d.generation, d.active_resources.clone(), d.catalog.clone(), cleanup, started)
        };
        let previous = i.published.borrow().preparation.clone();
        let (preparation, successful) = match prepare_and_tell(&i.shipping, &catalog, &active_resources) {
            Ok(p) => {
                let r = &p.report;
                if r.notes != told_notes {
                    for note in &r.notes {
                        tracing::warn!("{}", macca_locales::say("content_note", &[&note]));
                    }
                    told_notes = r.notes.clone();
                }
                let ms = r.duration.as_secs_f64() * 1000.0;
                match previous {
                    // Le même contenu : la même préparation, rien de neuf pour les joueurs.
                    Some(before) if before.content.resources == p.content.resources => {
                        tracing::debug!("contenu : inchangé ({ms:.1} ms)");
                        (Some(before), true)
                    }
                    _ => {
                        tracing::info!("{}", macca_locales::say("content_ready", &[&r.resources, &r.files, &r.objects_bytes, &r.read_files, &r.facts_objects, &format_args!("{ms:.1}"), &p.content.number, &p.manifest.len()]));
                        (Some(Arc::new(p)), true)
                    }
                }
            }
            Err(e) => {
                tracing::error!("{}", macca_locales::say("content_failed", &[&e]));
                (previous, false)
            }
        };
        if cleanup
            && successful
            && let Some(p) = &preparation
        {
            let removed = i.shipping.cleanup(p);
            if removed > 0 {
                tracing::info!("{}", macca_locales::say("content_swept", &[&removed]));
            }
        }
        done = generation;
        i.published.send_replace(Published { generation, preparation, started });
        if started && let Some(creations) = i.creations.get().cloned() {
            // À part : lire tous les fichiers d'une grosse création ne retarde ni un joueur, ni la préparation suivante.
            let _ = std::thread::Builder::new().name("macca-creations".into()).spawn(move || {
                for told in creations.look(&catalog, &active_resources) {
                    if told.alert { tracing::warn!("{}", told.text) } else { tracing::info!("{}", told.text) }
                }
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use macca_content::{ServerKey, SendSettings};

    fn write(root: &std::path::Path, path: &str, text: &str) {
        let p = root.join(path);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, text).unwrap();
    }

    /// Un contenu inchangé garde sa préparation ; un fichier changé en fait une, que la demande suivante attend.
    #[test]
    fn preparations_and_requests() {
        let d = tempfile::tempdir().unwrap();
        let root = d.path();
        write(root, "resources/sp-a/fxmanifest.lua", "fx_version 'cerulean'\nclient_script 'cl.lua'\n");
        write(root, "resources/sp-a/cl.lua", "print(1)\n");
        let catalog = Arc::new(Catalog::read(root));
        let key = ServerKey::from_seed(&[5; 32]);
        let shipping = Arc::new(Shipping::new(key, &root.join("cache"), SendSettings::default()));
        let c = ServerContent::launch(shipping, catalog).unwrap();
        let rt = tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap();
        let mut subscriber = c.subscribe();
        let g = c.started("sp-a");
        c.finished_startup();
        let end = c.generation();
        assert!(end > g);
        let p1 = rt.block_on(wait(&mut subscriber, end, true)).unwrap();
        assert_eq!(p1.content.resources.len(), 1);
        // Un redémarrage sans changement : la même préparation, le même numéro.
        c.stopped("sp-a");
        let g = c.started("sp-a");
        let p2 = rt.block_on(wait(&mut subscriber, g, false)).unwrap();
        assert!(Arc::ptr_eq(&p1, &p2) || p1.content.resources == p2.content.resources);
        // Un fichier changé : une nouvelle préparation, la ressource à la version suivante.
        write(root, "resources/sp-a/cl.lua", "print(2)\n");
        let g = c.started("sp-a");
        let p3 = rt.block_on(wait(&mut subscriber, g, false)).unwrap();
        assert!(p3.content.number > p1.content.number);
        assert_eq!(p3.content.resources[0].version, p1.content.resources[0].version + 1);
        c.stop();
    }
}
