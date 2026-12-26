//! Ce que la liaison demande à Windows : la mémoire partagée, ses deux événements, les processus de l'autre côté et le
//! travail qui arrête `macca-net` avec le jeu. Mémoire et événements sont réservés à l'utilisateur courant, sous un nom
//! tiré au sort à chaque partie ; un nom déjà pris est refusé, jamais réutilisé.

use std::time::Duration;

use windows_sys::Win32::Foundation::{
    CloseHandle, ERROR_ALREADY_EXISTS, GetLastError, HANDLE, INVALID_HANDLE_VALUE, LocalFree, WAIT_FAILED,
    WAIT_OBJECT_0, WAIT_TIMEOUT,
};
use windows_sys::Win32::Security::Authorization::{
    ConvertSidToStringSidW, ConvertStringSecurityDescriptorToSecurityDescriptorW, SDDL_REVISION_1,
};
use windows_sys::Win32::Security::Cryptography::{BCRYPT_USE_SYSTEM_PREFERRED_RNG, BCryptGenRandom};
use windows_sys::Win32::Security::{
    GetTokenInformation, PSECURITY_DESCRIPTOR, SECURITY_ATTRIBUTES, TOKEN_QUERY, TOKEN_USER, TokenUser,
};
use windows_sys::Win32::System::JobObjects::{
    AssignProcessToJobObject, CreateJobObjectW, JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
    JOBOBJECT_EXTENDED_LIMIT_INFORMATION, JobObjectExtendedLimitInformation, SetInformationJobObject,
};
use windows_sys::Win32::System::Memory::{
    CreateFileMappingW, FILE_MAP_ALL_ACCESS, MEMORY_BASIC_INFORMATION, MEMORY_MAPPED_VIEW_ADDRESS, MapViewOfFile,
    OpenFileMappingW, PAGE_READWRITE, UnmapViewOfFile, VirtualQuery,
};
use windows_sys::Win32::System::Threading::{
    CreateEventW, EVENT_MODIFY_STATE, GetCurrentProcess, OpenEventW, OpenProcess, OpenProcessToken,
    PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_SYNCHRONIZE, SYNCHRONIZATION_SYNCHRONIZE, SetEvent,
    WaitForMultipleObjects,
};

/// Le début du nom de chaque liaison ; la suite est tirée au sort (32 chiffres hexadécimaux).
pub const PREFIX: &str = "macca-link-";
/// Le même, pour une place gardée ([`crate::seat`]).
pub const SEAT_PREFIX: &str = "macca-seat-";

/// Un texte de Windows (UTF-16, fini par un zéro).
fn large(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(std::iter::once(0)).collect()
}

/// Le nom de l'objet dans l'espace de la session de l'utilisateur.
fn local(name: &str) -> Vec<u16> {
    large(&format!("Local\\{name}"))
}

fn error_last(what: &str) -> String {
    format!("{what}: {}", std::io::Error::last_os_error())
}

/// Un nom neuf, tiré au sort par le générateur du système : `prefix` et 32 chiffres hexadécimaux.
pub fn random_name(prefix: &str) -> Result<String, String> {
    let mut bytes = [0u8; 16];
    // SAFETY: un tampon de 16 octets à nous ; le générateur préféré du système, sans algorithme ouvert.
    let status =
        unsafe { BCryptGenRandom(std::ptr::null_mut(), bytes.as_mut_ptr(), 16, BCRYPT_USE_SYSTEM_PREFERRED_RNG) };
    if status != 0 {
        return Err(format!("the system random generator failed ({status:#x})"));
    }
    Ok(format!("{prefix}{}", bytes.iter().map(|o| format!("{o:02x}")).collect::<String>()))
}

/// Vrai si `name` est un nom tel que [`random_name`] les fait : `macca-net` n'ouvre rien d'autre.
pub fn valid_name(prefix: &str, name: &str) -> bool {
    name.strip_prefix(prefix)
        .is_some_and(|h| h.len() == 32 && h.bytes().all(|o| o.is_ascii_digit() || (b'a'..=b'f').contains(&o)))
}

/// Une liste de droits qui ne donne tout qu'à l'utilisateur courant : à poser sur chaque objet de la liaison.
struct Descriptor(PSECURITY_DESCRIPTOR);

impl Drop for Descriptor {
    fn drop(&mut self) {
        // SAFETY: alloué par ConvertStringSecurityDescriptorToSecurityDescriptorW, libéré une fois.
        unsafe { LocalFree(self.0) };
    }
}

impl Descriptor {
    fn alone_user() -> Result<Descriptor, String> {
        let sid = user_sid()?;
        // P : protégée (rien d'hérité) ; une seule entrée : tous les droits (GA) pour ce SID.
        let sddl = large(&format!("D:P(A;;GA;;;{sid})"));
        let mut descriptor: PSECURITY_DESCRIPTOR = std::ptr::null_mut();
        // SAFETY: un texte fini par zéro ; Windows alloue le descripteur, que `Descriptor` libère.
        let done = unsafe {
            ConvertStringSecurityDescriptorToSecurityDescriptorW(
                sddl.as_ptr(),
                SDDL_REVISION_1,
                &mut descriptor,
                std::ptr::null_mut(),
            )
        };
        if done == 0 {
            return Err(error_last("security descriptor"));
        }
        Ok(Descriptor(descriptor))
    }

    fn attributes(&self) -> SECURITY_ATTRIBUTES {
        SECURITY_ATTRIBUTES {
            nLength: size_of::<SECURITY_ATTRIBUTES>() as u32,
            lpSecurityDescriptor: self.0,
            bInheritHandle: 0,
        }
    }
}

/// Le SID de l'utilisateur du processus, en texte (`S-1-5-21-…`).
fn user_sid() -> Result<String, String> {
    // SAFETY: le jeton du processus, ouvert en lecture puis fermé ; le tampon est aligné sur 8 et assez grand (la
    // taille demandée à Windows) ; le texte rendu par ConvertSidToStringSidW est lu jusqu'à son zéro puis libéré.
    unsafe {
        let mut token: HANDLE = std::ptr::null_mut();
        if OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token) == 0 {
            return Err(error_last("process token"));
        }
        let mut size = 0u32;
        GetTokenInformation(token, TokenUser, std::ptr::null_mut(), 0, &mut size);
        let mut buffer = vec![0u64; (size as usize).div_ceil(8).max(1)];
        let read = GetTokenInformation(token, TokenUser, buffer.as_mut_ptr().cast(), (buffer.len() * 8) as u32, &mut size);
        CloseHandle(token);
        if read == 0 {
            return Err(error_last("token user"));
        }
        let user = &*(buffer.as_ptr() as *const TOKEN_USER);
        let mut text: *mut u16 = std::ptr::null_mut();
        if ConvertSidToStringSidW(user.User.Sid, &mut text) == 0 {
            return Err(error_last("user SID"));
        }
        let mut n = 0;
        while *text.add(n) != 0 {
            n += 1;
        }
        let sid = String::from_utf16_lossy(std::slice::from_raw_parts(text, n));
        LocalFree(text.cast::<std::ffi::c_void>());
        Ok(sid)
    }
}

/// Une mémoire partagée nommée, vue dans ce processus.
pub struct Region {
    view: *mut u8,
    size: usize,
    handle: HANDLE,
}

// SAFETY: la vue est une mémoire du processus qui vit autant que la `Region` ; ce qui la lit et l'écrit (les anneaux,
// les atomiques de l'en-tête) règle lui-même ses accès.
unsafe impl Send for Region {}
// SAFETY: la même raison.
unsafe impl Sync for Region {}

impl Region {
    /// Crée la mémoire `name` de `size` octets, mise à zéro, réservée à l'utilisateur courant. Un nom déjà pris est
    /// refusé (quelqu'un l'aurait créé avant nous).
    pub fn create(name: &str, size: usize) -> Result<Region, String> {
        let descriptor = Descriptor::alone_user()?;
        let attributes = descriptor.attributes();
        let large_name = local(name);
        // SAFETY: une mémoire du fichier d'échange, avec nos attributs et notre nom ; la poignée est fermée si la suite
        // échoue.
        unsafe {
            let handle = CreateFileMappingW(
                INVALID_HANDLE_VALUE,
                &attributes,
                PAGE_READWRITE,
                (size as u64 >> 32) as u32,
                size as u32,
                large_name.as_ptr(),
            );
            if handle.is_null() {
                return Err(error_last("shared memory"));
            }
            if GetLastError() == ERROR_ALREADY_EXISTS {
                CloseHandle(handle);
                return Err(format!("the shared memory name {name} is already taken"));
            }
            Region::see(handle, size)
        }
    }

    /// Ouvre la mémoire `name`, qui doit faire au moins `size` octets.
    pub fn open(name: &str, size: usize) -> Result<Region, String> {
        let large_name = local(name);
        // SAFETY: une ouverture par le nom ; la poignée est fermée si la suite échoue.
        unsafe {
            let handle = OpenFileMappingW(FILE_MAP_ALL_ACCESS, 0, large_name.as_ptr());
            if handle.is_null() {
                return Err(error_last("shared memory"));
            }
            Region::see(handle, size)
        }
    }

    /// # Safety
    /// `handle` est une mémoire partagée ouverte, que la `Region` rendue ferme (ou qui est fermée ici sur une erreur).
    unsafe fn see(handle: HANDLE, size: usize) -> Result<Region, String> {
        // SAFETY: la promesse de l'appelant ; la vue est vérifiée assez grande avant d'être rendue.
        unsafe {
            let view: MEMORY_MAPPED_VIEW_ADDRESS = MapViewOfFile(handle, FILE_MAP_ALL_ACCESS, 0, 0, size);
            if view.Value.is_null() {
                let e = error_last("shared memory view");
                CloseHandle(handle);
                return Err(e);
            }
            // Une mémoire plus petite que prévu (faite par un autre) : refusée avant d'y toucher.
            let mut info: MEMORY_BASIC_INFORMATION = std::mem::zeroed();
            let su = VirtualQuery(view.Value, &mut info, size_of::<MEMORY_BASIC_INFORMATION>());
            if su == 0 || info.RegionSize < size {
                UnmapViewOfFile(view);
                CloseHandle(handle);
                return Err(format!("the shared memory is smaller than {size} bytes"));
            }
            Ok(Region { view: view.Value.cast(), size, handle })
        }
    }

    pub fn base(&self) -> *mut u8 {
        self.view
    }

    pub fn size(&self) -> usize {
        self.size
    }
}

impl Drop for Region {
    fn drop(&mut self) {
        // SAFETY: la vue et la poignée de cette région, lâchées une fois.
        unsafe {
            UnmapViewOfFile(MEMORY_MAPPED_VIEW_ADDRESS { Value: self.view.cast() });
            CloseHandle(self.handle);
        }
    }
}

/// Un événement nommé, qui se remet seul à zéro (un réveil réveille une attente).
pub struct Event(HANDLE);

// SAFETY: une poignée d'événement s'utilise de n'importe quel fil.
unsafe impl Send for Event {}
// SAFETY: la même raison.
unsafe impl Sync for Event {}

impl Event {
    /// Crée l'événement `name`, réservé à l'utilisateur courant ; un nom déjà pris est refusé.
    pub fn create(name: &str) -> Result<Event, String> {
        let descriptor = Descriptor::alone_user()?;
        let attributes = descriptor.attributes();
        let large_name = local(name);
        // SAFETY: un événement à remise automatique, non signalé, avec nos attributs.
        unsafe {
            let handle = CreateEventW(&attributes, 0, 0, large_name.as_ptr());
            if handle.is_null() {
                return Err(error_last("event"));
            }
            if GetLastError() == ERROR_ALREADY_EXISTS {
                CloseHandle(handle);
                return Err(format!("the event name {name} is already taken"));
            }
            Ok(Event(handle))
        }
    }

    /// Ouvre l'événement `name` (pour le signaler et l'attendre).
    pub fn open(name: &str) -> Result<Event, String> {
        let large_name = local(name);
        // SAFETY: une ouverture par le nom.
        let handle = unsafe { OpenEventW(EVENT_MODIFY_STATE | SYNCHRONIZATION_SYNCHRONIZE, 0, large_name.as_ptr()) };
        if handle.is_null() {
            return Err(error_last("event"));
        }
        Ok(Event(handle))
    }

    /// Réveille celui qui attend (ou la prochaine attente). Un appel au système.
    pub fn signal(&self) {
        // SAFETY: notre poignée, ouverte avec le droit de la signaler.
        unsafe { SetEvent(self.0) };
    }

    pub fn handle(&self) -> HANDLE {
        self.0
    }
}

impl Drop for Event {
    fn drop(&mut self) {
        // SAFETY: notre poignée, fermée une fois.
        unsafe { CloseHandle(self.0) };
    }
}

/// Attend que l'une de ces poignées soit signalée, au plus `delay`. Rend son rang ; `None` : le délai est passé.
pub fn wait(handles: &[HANDLE], delay: Duration) -> Option<usize> {
    let ms = delay.as_millis().min(u128::from(u32::MAX - 1)) as u32;
    // SAFETY: des poignées ouvertes, que l'appelant garde le temps de l'attente.
    let r = unsafe { WaitForMultipleObjects(handles.len() as u32, handles.as_ptr(), 0, ms) };
    if r == WAIT_TIMEOUT || r == WAIT_FAILED {
        return None;
    }
    let rank = r.wrapping_sub(WAIT_OBJECT_0) as usize;
    (rank < handles.len()).then_some(rank)
}

/// Un autre processus, ouvert seulement pour savoir s'il vit encore.
pub struct Process(HANDLE);

// SAFETY: une poignée de processus s'utilise de n'importe quel fil.
unsafe impl Send for Process {}
// SAFETY: la même raison.
unsafe impl Sync for Process {}

impl Process {
    pub fn open(pid: u32) -> Result<Process, String> {
        // SAFETY: une ouverture par le numéro, avec le seul droit d'attendre et de lire l'état.
        let handle = unsafe { OpenProcess(PROCESS_SYNCHRONIZE | PROCESS_QUERY_LIMITED_INFORMATION, 0, pid) };
        if handle.is_null() {
            return Err(error_last("process"));
        }
        Ok(Process(handle))
    }

    /// Vrai si le processus est fini.
    pub fn finished(&self) -> bool {
        wait(&[self.0], Duration::ZERO).is_some()
    }

    pub fn handle(&self) -> HANDLE {
        self.0
    }
}

impl Drop for Process {
    fn drop(&mut self) {
        // SAFETY: notre poignée, fermée une fois.
        unsafe { CloseHandle(self.0) };
    }
}

/// Un travail de Windows qui arrête ses processus quand sa dernière poignée se ferme : `macca-net` y est mis, et il
/// s'arrête avec le jeu, même si le jeu s'arrête d'un coup.
pub struct Work(HANDLE);

// SAFETY: une poignée de travail s'utilise de n'importe quel fil.
unsafe impl Send for Work {}
// SAFETY: la même raison.
unsafe impl Sync for Work {}

impl Work {
    pub fn new() -> Result<Work, String> {
        // SAFETY: un travail sans nom ; sa limite est posée avant qu'aucun processus n'y entre.
        unsafe {
            let handle = CreateJobObjectW(std::ptr::null(), std::ptr::null());
            if handle.is_null() {
                return Err(error_last("job object"));
            }
            let mut limits: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = std::mem::zeroed();
            limits.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
            let done = SetInformationJobObject(
                handle,
                JobObjectExtendedLimitInformation,
                std::ptr::addr_of!(limits).cast(),
                size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32,
            );
            if done == 0 {
                let e = error_last("job object limits");
                CloseHandle(handle);
                return Err(e);
            }
            Ok(Work(handle))
        }
    }

    /// Met ce processus enfant dans le travail.
    pub fn add(&self, child: &std::process::Child) -> Result<(), String> {
        use std::os::windows::io::AsRawHandle;
        // SAFETY: notre travail, et la poignée du processus enfant, ouverte tant que `child` vit.
        if unsafe { AssignProcessToJobObject(self.0, child.as_raw_handle()) } == 0 {
            return Err(error_last("job object"));
        }
        Ok(())
    }
}

impl Drop for Work {
    fn drop(&mut self) {
        // SAFETY: notre poignée, fermée une fois : les processus du travail s'arrêtent.
        unsafe { CloseHandle(self.0) };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn name_draws_at_sort_is_new_valid_and() {
        let (a, b) = (random_name(PREFIX).unwrap(), random_name(PREFIX).unwrap());
        assert_ne!(a, b);
        assert!(valid_name(PREFIX, &a) && valid_name(PREFIX, &b), "{a} {b}");
        assert!(!valid_name(PREFIX, "macca-link-"));
        assert!(!valid_name(PREFIX, "macca-link-0123456789ABCDEF0123456789abcdef"));
        assert!(!valid_name(PREFIX, "Global\\macca-link-0123456789abcdef0123456789abcdef"));
        assert!(!valid_name(PREFIX, "macca-link-0123456789abcdef0123456789abcdef0"));
    }

    #[test]
    fn memory_created_once_and_opened_by_name() {
        let name = random_name(PREFIX).unwrap();
        let a = Region::create(&name, 1 << 16).unwrap();
        // Le même nom ne se crée pas deux fois.
        assert!(Region::create(&name, 1 << 16).is_err());
        let b = Region::open(&name, 1 << 16).unwrap();
        // SAFETY: deux vues de la même mémoire de 64 Kio.
        unsafe {
            *a.base().add(100) = 42;
            assert_eq!(*b.base().add(100), 42);
            assert_eq!(*b.base().add(101), 0);
        }
        // Plus grande que la mémoire : refusée.
        assert!(Region::open(&name, 1 << 20).is_err());
        assert!(Region::open(&random_name(PREFIX).unwrap(), 4096).is_err());
    }

    #[test]
    fn event_wakes_its_wait() {
        let name = random_name(PREFIX).unwrap();
        let e = Event::create(&name).unwrap();
        assert!(Event::create(&name).is_err());
        let other = Event::open(&name).unwrap();
        assert_eq!(wait(&[e.handle()], Duration::from_millis(1)), None);
        other.signal();
        assert_eq!(wait(&[e.handle()], Duration::from_secs(5)), Some(0));
        // Remis à zéro par l'attente.
        assert_eq!(wait(&[e.handle()], Duration::ZERO), None);
    }
}
