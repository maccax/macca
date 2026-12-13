//! Les essais aux limites de la couche, au faux hôte : pour chaque élément, le coût d'un appel, la limite, ce qui se
//! passe au-delà et la mémoire rendue ; un recul fait échouer l'essai. Ignorés par défaut, en version optimisée :
//! `cargo test --release --offline -p macca-resources -- --ignored --nocapture --test-threads=1 tests::limits::`.
use super::Bench;
use crate::clock::Clock;
use crate::transport::{Target, Message, Origin, Transport};
use std::time::{Duration, Instant};

pub fn time(f: impl FnOnce()) -> u64 {
    let t = Instant::now();
    f();
    t.elapsed().as_nanos().try_into().unwrap_or(u64::MAX)
}

#[derive(Default, Clone, Copy)]
pub struct Memory {
    // Somme des VM du périmètre. Le pic est un maximum observé, pas une borne.
    pub before: Option<usize>,
    pub peak: Option<usize>,
    pub after_stop: Option<usize>,
    pub private_before: Option<usize>,
    pub peak_private: Option<usize>,
    pub private_after: Option<usize>,
}

pub struct Case<'a> {
    pub element: &'a str,
    pub side: &'a str,
    pub volume: usize,
    pub unit: &'a str,
    pub operations: usize, // par lot, y compris un envoi tenté puis refusé
    pub setting: &'a str,
    pub effect: &'a str, // ok, refus_taille, quota, ...
}

// Comptabilité du processus d'essai courant (K32GetProcessMemoryInfo, VirtualQuery).
#[cfg(windows)]
fn memory_process() -> (Option<usize>, Option<usize>) {
    #[repr(C)]
    #[derive(Default)]
    struct Counters {
        size: u32,
        faults: u32,
        peak_resident: usize,
        resident: usize,
        peak_page: usize,
        page: usize,
        peak_page_non: usize,
        non_page: usize,
        engagement: usize,
        peak_engagement: usize,
        private: usize,
    }
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetCurrentProcess() -> *mut std::ffi::c_void;
        fn K32GetProcessMemoryInfo(h: *mut std::ffi::c_void, c: *mut Counters, size: u32)
        -> i32;
    }
    let size = std::mem::size_of::<Counters>() as u32;
    let mut c = Counters {
        size,
        ..Counters::default()
    };
    // SAFETY: pseudo-handle courant, structure de sortie locale, taille de cette version EX.
    assert_ne!(
        unsafe { K32GetProcessMemoryInfo(GetCurrentProcess(), &mut c, size) },
        0
    );
    (Some(c.private), Some(c.resident))
}
#[cfg(not(windows))]
fn memory_process() -> (Option<usize>, Option<usize>) {
    (None, None)
}
fn private() -> Option<usize> {
    memory_process().0
}

/// Mémoire engagée des allocations privées qui contiennent au moins une page exécutable.
/// Cette mesure inclut la partie libre des blocs du JIT. Les DLL et l'image du banc sont exclues.
#[cfg(all(windows, target_pointer_width = "64"))]
fn executables_blocks() -> Option<usize> {
    #[derive(Default)]
    #[repr(C)]
    struct Region {
        base: usize,
        allocation: usize,
        initial_protection: u32,
        partition: u16,
        size: usize,
        state: u32,
        protection: u32,
        kind: u32,
    }
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn VirtualQuery(
            address: *const std::ffi::c_void,
            region: *mut Region,
            size: usize,
        ) -> usize;
    }
    let mut address = 0usize;
    let mut base = 0;
    let mut engage = 0;
    let mut executable = false;
    let mut total = 0;
    loop {
        let mut r = Region::default();
        // SAFETY: consultation des attributs dans notre processus, tampon local de la taille indiquée.
        let read =
            unsafe { VirtualQuery(address as *const _, &mut r, std::mem::size_of::<Region>()) };
        if read == 0 {
            assert!(address > 0);
            break;
        }
        assert_eq!(read, std::mem::size_of::<Region>());
        if r.allocation != base {
            if executable {
                total += engage;
            }
            base = r.allocation;
            engage = 0;
            executable = false;
        }
        if r.state == 0x1000 && r.kind == 0x20000 {
            // MEM_COMMIT, MEM_PRIVATE
            engage += r.size;
            executable |= matches!(r.protection & 0xff, 0x10 | 0x20 | 0x40 | 0x80);
        }
        let sequence = r.base.checked_add(r.size).unwrap();
        assert!(sequence > address);
        address = sequence;
    }
    Some(total + if executable { engage } else { 0 })
}
#[cfg(not(all(windows, target_pointer_width = "64")))]
fn executables_blocks() -> Option<usize> {
    None
}

#[allow(clippy::too_many_arguments)]
fn line(
    element: &str,
    measure: &str,
    n: usize,
    value: impl std::fmt::Display,
    unit: &str,
    limit: &str,
    effect: &str,
    setting: &str,
) {
    println!("FICHE\t{element}\t{measure}\t{n}\t{value}\t{unit}\t{limit}\t{effect}\t{setting}");
}

impl Case<'_> {
    fn boundary(&self) -> (&str, &str) {
        match self.element {
            "message" => (
                "nom UTF-8 + arguments msgpack ≤ plafond",
                if self.effect == "ok" {
                    "livré ; plafond+1 refusé et signalé"
                } else {
                    "refusé et signalé ; aucune livraison"
                },
            ),
            "chaine_gardee" => (
                "quota de 8 Mio par état, tampons compris",
                if self.effect == "quota" {
                    "allocation refusée ; voisine disponible"
                } else {
                    "allouée ; surcharge refusée"
                },
            ),
            "wait0" => (
                "10 000 fils éprouvés",
                "travail dans le tick ; budget script indicatif, au-delà de 10 000 non mesuré",
            ),
            "minuterie_pose" | "minuterie_reveil" => (
                "100 000 minuteries éprouvées",
                "échéances groupées dans un tick ; palier supérieur non mesuré",
            ),
            "ressources_demarrage"
            | "ressources_tick"
            | "ressources_arret"
            | "resmon_releve"
            | "resmon_tableau" => (
                "1 000 états clients éprouvés",
                "palier supérieur non mesuré ; aucun quota global dans le banc",
            ),
            "diffusion_envoi" | "diffusion_canal" | "diffusion_proche" => (
                "5 000 connexions éprouvées",
                "files sans borne ; au-delà de 5 000 non mesuré",
            ),
            "redemarrage" => (
                if self.volume == 5000 {
                    "5 000 cycles successifs"
                } else {
                    "1 000 cycles successifs"
                },
                "dérive privée vérifiée après chauffe",
            ),
            "endurance_tick" | "endurance_minute" => (
                "durée murale du banc",
                "progression et livraisons contrôlées",
            ),
            "garde" => (
                "garde réglée à 50 ms",
                "fil coupé et signalé ; la voisine avance",
            ),
            "battements" => (
                "4 battements par appel",
                "la dette est reprise aux appels suivants",
            ),
            "gc_pression" => ("≥ 91 % du plafond de 8 Mio", self.effect),
            "identite_creation" | "identite_publication" | "identite_destruction" => (
                "10 000 entités éprouvées",
                "ancienne génération et séquence répétée refusées",
            ),
            "debit_entrees" => (
                "200 événements en rafale par joueur",
                "excédent refusé et signalé ; crédit reconstitué à 50/s",
            ),
            e if e.starts_with("gc_") => (
                "budget partagé par tick",
                "un pas commencé peut déborder ; limite mémoire par état",
            ),
            _ => ("10 000 opérations éprouvées", "palier supérieur non mesuré"),
        }
    }

    fn emit(&self, batches: &mut [u64], mem: Memory) {
        assert!(!batches.is_empty() && self.operations > 0);
        batches.sort_unstable();
        let n = batches.len();
        let q = |p: usize| batches[(n * p).div_ceil(100) - 1];
        let (limit, effect) = self.boundary();
        let write = |name: &str, value: String, unit: &str| {
            line(
                self.element,
                &format!("{name} ({} ; {})", self.side, self.unit),
                self.volume,
                value,
                unit,
                limit,
                effect,
                self.setting,
            )
        };
        write("échantillons", n.to_string(), "lots");
        if n == 1 {
            write("temps du lot", batches[0].to_string(), "ns");
        } else {
            for (name, t) in [
                ("lot p50", q(50)),
                ("lot p95", q(95)),
                ("lot p99", q(99)),
                ("lot max", batches[n - 1]),
            ] {
                write(name, t.to_string(), "ns");
            }
        }
        write(
            "coût unitaire du lot médian",
            format!("{:.2}", q(50) as f64 / self.operations as f64),
            "ns/op",
        );
        for (name, bytes) in [
            ("Luau avant", mem.before),
            ("Luau en charge observé", mem.peak),
            ("Luau après arrêt", mem.after_stop),
            ("privé avant", mem.private_before),
            ("privé en charge observé", mem.peak_private),
            ("privé après arrêt", mem.private_after),
        ] {
            if let Some(v) = bytes {
                write(name, v.to_string(), "octets");
            }
        }
        if let Some(after) = mem.after_stop {
            assert_eq!(after, 0, "mémoire Luau encore active");
        }
        let ns_cap = match (self.element, self.volume) {
            ("wait0", 10_000) => Some(7_000_000),
            ("diffusion_envoi" | "diffusion_canal" | "diffusion_proche", 5_000) => Some(4_000_000),
            ("resmon_tableau", 1_000) => Some(45_000_000),
            _ => None,
        };
        if let Some(max) = ns_cap {
            assert!(q(95) <= max, "{} p95 {} ns > {max} ns", self.element, q(95));
        }
        let max_median = match (self.element, self.volume) {
            ("minuterie_pose", 100_000) => Some(180_000_000),
            ("minuterie_reveil", 100_000) => Some(40_000_000),
            _ => None,
        };
        if let Some(max) = max_median {
            assert!(
                q(50) <= max,
                "{} médiane {} ns > {max} ns",
                self.element,
                q(50)
            );
        }
    }
}

const TIERS: [usize; 5] = [1, 10, 100, 1_000, 10_000];
const R: &str = "sp-essai";

/// Le parent borne aussi le cas où la garde cesserait complètement de rendre la main.
#[test]
#[ignore = "garde en processus isolé"]
fn guard() {
    const CHILD: &str = "MACCA_BENCH_GUARD_CHILD";
    if std::env::var_os(CHILD).is_none() {
        let mut child = std::process::Command::new(std::env::current_exe().unwrap())
            .args([
                "--ignored",
                "--exact",
                &format!("{}::guard", module_path!().split_once("::").unwrap().1),
                "--nocapture",
            ])
            .env(CHILD, "1")
            .spawn()
            .unwrap();
        let start = Instant::now();
        loop {
            if let Some(end) = child.try_wait().unwrap() {
                assert!(end.success());
                return;
            }
            if start.elapsed() > Duration::from_secs(10) {
                child.kill().unwrap();
                let _ = child.wait();
                panic!("le processus de la garde n'a pas rendu la main en 10 secondes");
            }
            std::thread::sleep(Duration::from_millis(5));
        }
    }
    let mut b = Bench::with_clock(Clock::real());
    b.settings.guard = Duration::from_millis(50);
    b.settings.client_budget = Duration::ZERO;
    b.simple(
        R,
        "function Bloquer() CreateThread(function() while true do end end) end",
        "",
    );
    b.simple(
        "voisine",
        "N=0; CreateThread(function() while true do N+=1; Wait(0) end end)",
        "",
    );
    b.launch_client_alone();
    let before = mem(&b);
    let mut peak = before;
    let mut batches = Vec::new();
    for _ in 0..9 {
        let before: usize = b.client_side("voisine", "return N");
        b.client_side::<()>(R, "Bloquer()");
        batches.push(time(|| b.round()));
        peak = peak.max(mem(&b));
        assert!(b.text().contains("script interrupted"));
        assert_eq!(b.client_side::<usize>("voisine", "return N"), before + 1);
        assert_eq!(
            b.client
                .as_ref()
                .unwrap()
                .engine()
                .snapshot()
                .iter()
                .find(|l| l.resource == R)
                .unwrap()
                .threads,
            0
        );
    }
    assert!(
        batches.iter()
            .all(|&ns| (50_000_000..1_000_000_000).contains(&ns))
    );
    b.client.as_ref().unwrap().stop();
    b.rounds(2);
    Case {
        element: "garde",
        side: "client",
        volume: 1,
        unit: "boucle par tick",
        operations: 1,
        setting: "guard=50ms",
        effect: "coupée",
    }
    .emit(
        &mut batches,
        Memory {
            before: Some(before),
            peak: Some(peak),
            after_stop: Some(mem(&b)),
            ..Default::default()
        },
    );
}

#[test]
#[ignore = "pression avec le moteur et une voisine"]
fn pressure_in_client() {
    const CAP: usize = 8 << 20;
    for budget in [0, 250, 500] {
        let mut b = Bench::with_clock(Clock::real());
        b.settings.memory_max = CAP;
        b.settings.client_gc_budget = Duration::from_micros(budget);
        b.simple(
            R,
            r#"
            Vivants={}; N=0
            function Ajouter(i) Vivants[i]=string.rep('m',32768)..i end
            CreateThread(function() while true do
                for i=1,64 do Dernier={i,N,i+N} end
                N+=1; Wait(0)
            end end)
        "#,
            "",
        );
        b.simple(
            "voisine",
            "N=0; CreateThread(function() while true do N+=1; Wait(0) end end)",
            "",
        );
        b.launch_client_alone();
        let engine = b.client.as_ref().unwrap().engine();
        let state = engine.active(R).unwrap();
        let weak = state.lua.weak();
        let before = state.lua.used_memory();
        let add: mlua::Function = state.lua.globals().get("Ajouter").unwrap();
        // Remplir avec des chaînes distinctes, puis vérifier le volume réellement vivant.
        let mut i = 0;
        loop {
            state.lua.gc_collect().unwrap();
            if state.lua.used_memory() * 100 >= CAP * 91 {
                break;
            }
            i += 1;
            add.call::<()>(i).unwrap();
        }
        let in_pressure = state.lua.used_memory();
        let initial: usize = b.client_side("voisine", "return N");
        let active: usize = b.client_side(R, "return N");
        let gc = || {
            engine
                .snapshot()
                .iter()
                .find(|l| l.resource == R)
                .unwrap()
                .us_cleanup
        };
        let initial_gc = gc();
        let mut peak = in_pressure;
        let mut batches: Vec<_> = (0..512)
            .map(|_| {
                let duration = time(|| b.round());
                peak = peak.max(state.lua.used_memory());
                duration
            })
            .collect();
        assert_eq!(b.client_side::<usize>("voisine", "return N"), initial + 512);
        let rounds = state.lua.globals().get::<usize>("N").unwrap() - active;
        let journal = b.text();
        let effect = if rounds < 512 {
            assert!(journal.contains("not enough memory"), "{journal}");
            assert_eq!(
                engine
                    .snapshot()
                    .iter()
                    .find(|l| l.resource == R)
                    .unwrap()
                    .threads,
                0
            );
            "quota atteint, fil arrêté et signalé, voisine à 512/512"
        } else {
            assert_eq!(rounds, 512);
            assert!(!journal.contains("error"), "{journal}");
            "512 tours de chaque ressource"
        };
        let service = gc() - initial_gc;
        assert_eq!(service == 0, budget == 0);
        state.lua.globals().set("Vivants", mlua::Value::Nil).unwrap();
        b.rounds(1024);
        let after = state.lua.used_memory();
        let setting = format!("client_gc_budget={budget}µs, memory_max=8Mo");
        for (measure, value, unit) in [
            ("tas vivant avant les ticks", in_pressure, "octets"),
            ("tours producteur achevés", rounds, "ticks"),
            ("tours voisine achevés", 512, "ticks"),
            ("temps GC cumulé resmon", service as usize, "µs"),
            ("tas 1 024 ticks après relâche", after, "octets"),
        ] {
            line(
                "gc_pression",
                measure,
                512,
                value,
                unit,
                "≥ 91 % de 8 Mio avant les ticks",
                effect,
                &setting,
            );
        }
        if budget > 0 {
            assert_eq!(
                rounds, 512,
                "le producteur doit survivre avec le pilote actif"
            );
            assert!(after < CAP / 2);
        }
        drop((add, state));
        b.client.as_ref().unwrap().stop();
        b.rounds(2);
        assert!(weak.try_upgrade().is_none());
        Case {
            element: "gc_pression",
            side: "client",
            volume: 512,
            unit: "ticks sous pression",
            operations: 1,
            setting: &setting,
            effect,
        }
        .emit(
            &mut batches,
            Memory {
                before: Some(before),
                peak: Some(peak),
                after_stop: Some(mem(&b)),
                ..Default::default()
            },
        );
        healthy(&b);
    }
}

#[test]
#[ignore = "frontieres"]
fn state_cap_boundary() {
    for size in [1 << 20, 4 << 20, 8 << 20, 9 << 20] {
        let mut b = Bench::new();
        b.settings.memory_max = 8 << 20;
        b.simple(
            R,
            "function Garder(n) Temoin=string.rep('z',n); return #Temoin end",
            "",
        );
        b.simple("sp-voisine", "Valeur=7", "");
        b.launch_client_alone();
        let before = mem(&b);
        let result = {
            let f: mlua::Function = b.client_side(R, "return Garder");
            // Le chargement de la fonction de test reste hors du chronométrage ci-dessous.
            let departure = Instant::now();
            let r = f.call::<usize>(size);
            (r, departure.elapsed().as_nanos() as u64)
        };
        let peak = mem(&b);
        let (response, ns) = result;
        let effect = match response {
            Ok(n) => {
                assert_eq!(n, size);
                "ok"
            }
            Err(mlua::Error::MemoryError(_)) => "quota",
            Err(e) => panic!("erreur distincte du quota : {e}"),
        };
        if size >= 8 << 20 {
            assert_eq!(effect, "quota");
        }
        if size == 1 << 20 {
            assert_eq!(effect, "ok");
        }
        assert_eq!(b.client_side::<usize>("sp-voisine", "return Valeur"), 7);
        b.client.as_ref().unwrap().stop();
        b.rounds(2);
        Case {
            element: "chaine_gardee",
            side: "client",
            volume: size,
            unit: "octets_texte",
            operations: 1,
            setting: "memory_max=8Mo",
            effect,
        }
        .emit(
            &mut [ns],
            Memory {
                before: Some(before),
                peak: Some(peak),
                after_stop: Some(mem(&b)),
                ..Default::default()
            },
        );
    }
}

#[test]
#[ignore = "saturation volontaire d'un état de 8 Mio"]
fn queues_boundary() {
    for (element, instruction) in [
        ("wait0_quota", "CreateThread(Travail)"),
        ("minuterie_quota", "SetTimeout(3600000,Travail)"),
    ] {
        let mut b = Bench::new();
        b.settings.memory_max = 8 << 20;
        b.simple(
            R,
            &format!(
                "N=0; function Travail() while true do Wait(0) end end;
            RegisterCommand('charger',function() for i=1,20000 do {instruction}; N=i end end)"
            ),
            "",
        );
        b.simple(
            "voisine",
            "N=0; CreateThread(function() while true do N+=1; Wait(0) end end)",
            "",
        );
        b.launch_client_alone();
        let engine = b.client.as_ref().unwrap().engine();
        let vm = engine.active(R).unwrap();
        let weak = vm.lua.weak();
        let departure: usize = b.client_side("voisine", "return N");
        let time = time(|| assert!(engine.command("charger", 0)));
        let journal = b.text();
        let admitted = vm.lua.globals().get::<usize>("N").unwrap();
        assert!(
            (1..20000).contains(&admitted) && journal.contains("not enough memory"),
            "{admitted}: {journal}"
        );
        let setting = "memory_max=8Mo";
        let limit = format!("{admitted} créations achevées pour cet état et ce script");
        let effect = "création suivante refusée et signalée ; voisine vivante";
        line(
            element,
            "créations achevées avant le premier refus",
            20000,
            admitted,
            "créations",
            &limit,
            effect,
            setting,
        );
        line(
            element,
            "temps jusqu'au premier refus",
            admitted + 1,
            time,
            "ns",
            &limit,
            effect,
            setting,
        );
        line(
            element,
            "tas Luau après le refus",
            admitted,
            vm.lua.used_memory(),
            "octets",
            &limit,
            effect,
            setting,
        );
        drop(vm);
        b.rounds(3);
        assert_eq!(b.client_side::<usize>("voisine", "return N"), departure + 3);
        engine.stop(R);
        b.round();
        assert!(weak.try_upgrade().is_none());
        b.client.as_ref().unwrap().stop();
        b.rounds(2);
        assert_eq!(mem(&b), 0);
        line(
            element,
            "Luau après arrêt",
            admitted,
            0,
            "octets",
            &limit,
            effect,
            setting,
        );
    }
}

#[test]
#[ignore = "paliers"]
fn calls_limit() {
    for (element, operation, setting) in [
        ("boucle_temoin", "s+=i%7", "jit"),
        ("native_scalaire", "s+=GetClockHours()", "faux hôte muet"),
        (
            "native_vecteur",
            "s+=GetEntityCoords(0).x",
            "faux hôte muet",
        ),
        ("vecteur", "s+=vector3(i,2,3).x", "type vector Luau"),
        (
            "evenement_local",
            "TriggerEvent('vu',i)",
            "gestionnaires abonnés",
        ),
        ("export", "s+=exports['sp-lib']:lire(i)", "profondeur_max"),
        (
            "json_encode",
            "s+=#json.encode({i,2,3})",
            "taille et profondeur",
        ),
        (
            "json_decode",
            "s+=json.decode('[1,2,3]')[1]",
            "taille et profondeur",
        ),
        (
            "msgpack_encode",
            "s+=#msgpack.pack(i,2,3)",
            "taille et profondeur",
        ),
        (
            "msgpack_decode",
            "s+=msgpack.unpack(Paquet)",
            "taille et profondeur",
        ),
        (
            "convar",
            "s+=#GetConvar('sp:test','x')",
            "set/setr, aucun quota par lecture",
        ),
        ("commande", "ExecuteCommand('toucher')", "commande locale"),
        (
            "abonnement",
            "local id=AddEventHandler('repos',Vide); RemoveEventHandler(id)",
            "aucun quota dédié",
        ),
        (
            "minuterie_annulee",
            "local id=SetTimeout(60000,Vide); assert(ClearTimeout(id))",
            "memory_max",
        ),
        (
            "promesse_resolue",
            "local p=promise.new(); p:resolve(i); s+=Citizen.Await(p)",
            "aucun quota dédié",
        ),
        ("empreinte", "s+=GetHashKey('adder')", "aucun réglage dédié"),
        (
            "etat_global_lecture",
            "s+=(GlobalState.charge or 0)",
            "taille de la valeur",
        ),
        (
            "creation_table",
            "local t={x=i,y=i}; s+=t.x",
            "paramètres GC",
        ),
    ] {
        for n in TIERS {
            let mut b = Bench::with_clock(Clock::real());
            b.host.silence();
            b.simple("sp-lib", "exports('lire',function(i) return i end)", "");
            let code = format!(
                "Recu=0; function Vide() end; RegisterCommand('toucher',function() Recu+=1 end); AddEventHandler('vu',function(i) Recu+=1 end); Paquet=msgpack.pack(1,2,3); function Lot(n) local s=0; for i=1,n do {operation} end return s end"
            );
            b.simple(R, &code, "");
            b.launch_client_alone();
            let before = mem(&b);
            let mut batches = Vec::with_capacity(128);
            let mut peak = before;
            {
                let f: mlua::Function = b.client_side(R, "return Lot");
                for round in 0..36 {
                    let duration = time(|| {
                        std::hint::black_box(f.call::<f64>(n).unwrap());
                    });
                    if round >= 4 {
                        batches.push(duration);
                    }
                    b.round(); // isoler le coût synchrone de l'appel et celui de l'entretien par image
                    if round % 4 == 0 {
                        peak = peak.max(mem(&b));
                    }
                }
            }
            if matches!(element, "evenement_local" | "commande") {
                assert_eq!(b.client_side::<usize>(R, "return Recu"), 36 * n);
            }
            b.client.as_ref().unwrap().stop();
            b.rounds(2);
            Case {
                element,
                side: "client",
                volume: n,
                unit: "appels",
                operations: n,
                setting,
                effect: "ok",
            }
            .emit(
                &mut batches,
                Memory {
                    before: Some(before),
                    peak: Some(peak),
                    after_stop: Some(mem(&b)),
                    ..Default::default()
                },
            );
            healthy(&b);
        }
    }
}

#[test]
#[ignore = "temps réseau et dette du serveur"]
fn ticks_and_time() {
    use crate::time::{Grid, Server};
    let mut b = Bench::new();
    let script = "function Lire(n) local s=0; for i=1,n do s+=GetServerTick()+GetNetworkTime() end return s end";
    b.simple(R, script, script);
    b.launch();
    b.advance(50);
    let before = two_mem(&b);
    let grid = Grid::new(60, 0, 0).unwrap();
    let setting = "scripting_serverTickRate=60 (30 à 120 Hz)";
    assert!(Grid::new(29, 0, 0).is_none() && Grid::new(121, 0, 0).is_none());
    for n in TIERS {
        let mut batches = Vec::new();
        let mut calls = 0;
        for _ in 0..32 {
            let mut server = Server {
                session: 1,
                grid,
                sv: 0,
            };
            let mut passes = 0;
            let mut debt = n as u64;
            let mut first = None;
            let mut last = 0;
            batches.push(time(|| {
                while debt != 0 {
                    debt = server.beat(grid.date(n as u64), |sv, date| {
                        last += 1;
                        assert_eq!((sv, date), (last, grid.date(sv)));
                    });
                    first.get_or_insert(debt);
                    passes += 1;
                }
            }));
            assert_eq!(first, Some(n.saturating_sub(4) as u64));
            assert_eq!(passes, n.div_ceil(4));
            assert_eq!(last, n as u64);
            calls = passes;
        }
        line(
            "battements",
            "appels pour résorber le retard",
            n,
            calls,
            "appels",
            "4 battements par appel",
            "solde repris aux appels suivants",
            setting,
        );
        Case {
            element: "battements",
            side: "serveur Rust",
            volume: n,
            unit: "battements dus",
            operations: n,
            setting,
            effect: "ok",
        }
        .emit(&mut batches, Memory::default());
        for (side, read) in [
            (
                "serveur",
                b.server_side::<mlua::Function>(R, "return Lire"),
            ),
            ("client", b.client_side::<mlua::Function>(R, "return Lire")),
        ] {
            let un = read.call::<i64>(1).unwrap();
            assert!(un >= 50);
            let mut batches: Vec<_> = (0..32)
                .map(|_| time(|| assert_eq!(read.call::<i64>(n).unwrap(), un * n as i64)))
                .collect();
            Case {
                element: "horloge_lecture",
                side,
                volume: n,
                unit: "paires heure et battement",
                operations: n,
                setting,
                effect: "ok",
            }
            .emit(&mut batches, Memory::default());
        }
    }
    let after_reads = two_mem(&b);
    b.server.as_ref().unwrap().stop();
    b.rounds(2);
    assert_eq!(two_mem(&b), 0);
    for (measure, bytes) in [
        ("Luau des deux côtés avant les lots", before),
        ("Luau après les lots de lectures", after_reads),
        ("Luau après arrêt", two_mem(&b)),
    ] {
        line(
            "horloge_lecture",
            measure,
            10000,
            bytes,
            "octets",
            "client admis et serveur à 60 Hz",
            "deux états arrêtés",
            setting,
        );
    }
    healthy(&b);
}

#[test]
#[ignore = "identités réseau"]
fn entities_registry() {
    use crate::world::{Player, Registry};
    let j = Player(1, 1);
    for n in TIERS {
        let mut creations = Vec::new();
        let mut publications = Vec::new();
        let mut stops = Vec::new();
        let mut memory = Memory {
            private_before: private(),
            ..Default::default()
        };
        for _ in 0..32 {
            let mut registry = Registry::default();
            let mut ids = Vec::with_capacity(n);
            creations.push(time(|| {
                for _ in 0..n {
                    ids.push(registry.create(0, Some(j), 0).unwrap());
                }
            }));
            memory.peak_private = memory.peak_private.max(private());
            publications.push(time(|| {
                for id in &ids {
                    assert!(registry.accept(*id, j, 0, 1, 1, 1, 1));
                }
            }));
            for id in &ids {
                assert!(!registry.accept(*id, j, 0, 1, 1, 1, 1));
            }
            stops.push(time(|| {
                for id in &ids {
                    assert!(registry.destroy(*id));
                }
            }));
            for old in ids.iter().rev() {
                let new = registry.create(0, Some(j), 1).unwrap();
                assert_eq!(new.index, old.index);
                assert_ne!(new.generation, old.generation);
                assert!(!registry.accept(*old, j, 0, 1, 1, 1, 2));
                assert!(registry.accept(new, j, 0, 1, 1, 1, 2));
            }
        }
        memory.private_after = private();
        for (element, batches) in [
            ("identite_creation", &mut creations),
            ("identite_publication", &mut publications),
            ("identite_destruction", &mut stops),
        ] {
            Case {
                element,
                side: "registre serveur",
                volume: n,
                unit: "entités",
                operations: n,
                setting: "génération et mandat ; aucun quota dédié",
                effect: "ok",
            }
            .emit(batches, memory);
        }
    }
}

#[test]
#[ignore = "paliers"]
fn gc_not_limit() {
    use crate::engine::cleanup::{Pilot, Tracked};
    for n in [1, 10, 100] {
        for us_envelope in [0, 250, 500] {
            let pilot = Pilot::default();
            let vms: Vec<_> = (0..n)
                .map(|i| {
                    let vm = mlua::Lua::new();
                    vm.set_memory_limit(16 << 20).unwrap();
                    let batch: mlua::Function = vm
                        .load("return function(n) for i=1,n do local t={i,i+1}; Dernier=t end end")
                        .eval()
                        .unwrap();
                    let tracked = Tracked::open(&vm, i as u32, 16 << 20);
                    (vm, batch, tracked)
                })
                .collect();
            let weak: Vec<_> = vms.iter().map(|(vm, _, _)| vm.weak()).collect();
            let heap = || vms.iter().map(|(vm, _, _)| vm.used_memory()).sum::<usize>();
            let mut peak = heap();
            let before = peak;
            let mut images = Vec::new();
            let mut gc = Vec::new();
            let mut overruns = Vec::new();
            for tick in 1..=640 {
                let mut step_ns = 0;
                let mut overflow = 0;
                let total = time(|| {
                    for (i, (vm, batch, tracked)) in vms.iter().enumerate() {
                        batch.call::<()>(if i == 0 { 512 } else { 8 }).unwrap();
                        if us_envelope > 0 {
                            pilot.observer(tracked, tick, vm.used_memory());
                        }
                    }
                    let budget = Duration::from_micros(us_envelope);
                    let summary = pilot.image(tick, budget);
                    assert!(summary.visits <= 64 && summary.step <= 2 * summary.visits);
                    if us_envelope == 0 {
                        assert_eq!(summary.step, 0);
                    }
                    step_ns = summary.duration.as_nanos() as u64;
                    overflow = summary.duration.saturating_sub(budget).as_nanos() as u64;
                });
                if tick > 128 {
                    images.push(total);
                    gc.push(step_ns);
                    overruns.push(overflow);
                }
                if tick % 16 == 0 {
                    peak = peak.max(heap());
                }
            }
            if us_envelope > 0 {
                assert!(gc.iter().any(|t| *t > 0));
            }
            drop(vms);
            assert!(weak.iter().all(|w| w.try_upgrade().is_none()));
            let memory = Memory {
                before: Some(before),
                peak: Some(peak),
                after_stop: Some(0),
                ..Default::default()
            };
            for (element, batches) in [
                ("gc_image_entiere", &mut images),
                ("gc_explicite_image", &mut gc),
                ("gc_depassement", &mut overruns),
            ] {
                Case {
                    element,
                    side: "VM du banc",
                    volume: n,
                    unit: "etats",
                    operations: 1,
                    setting: &format!("budget_us={us_envelope} goal=200 mul=200 pas=1"),
                    effect: "ok",
                }
                .emit(batches, memory);
            }
        }
    }
}

#[test]
#[ignore = "frontieres"]
fn keeper_function_return_at_initial_level() {
    let mut b = Bench::new();
    b.simple(
        "sp-donneur",
        "exports('fabrique',function() return function(i) return i+1 end end)",
        "",
    );
    b.simple(
        R,
        "function Rafale(n) for i=1,n do local f=exports['sp-donneur']:fabrique(); assert(f(i)==i+1) end end",
        "",
    );
    b.launch_client_alone();
    let m = b.client.as_ref().unwrap().engine();
    let initial = m.references_count();
    for _ in 0..4 {
        b.client_side::<()>(R, "Rafale(128)");
        // Diagnostic hors délai avec les deux états encore en marche. Le ménage vide a_liberer.
        for _ in 0..2 {
            for r in m.active_resources() {
                r.lua.gc_collect().unwrap();
            }
            b.round();
        }
        assert_eq!(m.references_count(), initial);
    }
    line(
        "references_fonctions",
        "références après quatre rafales de 128",
        512,
        m.references_count(),
        "références",
        "retour au nombre initial",
        "deux collections diagnostiques et deux tours par rafale",
        "références inter-ressources",
    );
    healthy(&b);
}

fn mem(b: &Bench) -> usize {
    b.client
        .as_ref()
        .unwrap()
        .engine()
        .active_resources()
        .iter()
        .map(|r| r.lua.used_memory())
        .sum()
}

fn two_mem(b: &Bench) -> usize {
    mem(b)
        + b.server
            .as_ref()
            .unwrap()
            .engine()
            .active_resources()
            .iter()
            .map(|r| r.lua.used_memory())
            .sum::<usize>()
}

fn client(script: &str, clock: Clock) -> Bench {
    let mut b = Bench::with_clock(clock);
    b.host.silence();
    b.simple(R, script, "");
    b.launch_client_alone();
    b
}

fn stop(b: &Bench) {
    let m = b.client.as_ref().unwrap().engine();
    let weak = m.active(R).unwrap().lua.weak();
    m.stop(R);
    b.rounds(2);
    assert!(
        weak.try_upgrade().is_none(),
        "la génération retient encore sa VM"
    );
}

fn healthy(b: &Bench) {
    let s = b.text();
    assert!(
        !s.contains("error") && !s.contains("not sent") && !s.contains("rejected"),
        "{s}"
    );
}

#[test]
#[ignore = "paliers"]
fn wait_limit() {
    for n in TIERS {
        let b = client(
            "Compteur=0; function Lancer(n) for i=1,n do CreateThread(function() while true do Compteur+=1; Wait(0) end end) end end",
            Clock::real(),
        );
        let before = mem(&b);
        b.client_side::<()>(R, &format!("Lancer({n})"));
        b.rounds(64);
        let first: usize = b.client_side(R, "return Compteur");
        let engine = b.client.as_ref().unwrap().engine();
        let before_us = engine.snapshot()[0].total_us;
        let mut batches: Vec<_> = (0..512).map(|_| time(|| b.round())).collect();
        let invoice = engine.snapshot()[0].total_us - before_us;
        line(
            "wait0",
            "temps moyen attribué par resmon par tick",
            n,
            format!("{:.2}", invoice as f64 / 512.),
            "µs",
            "fenêtre de 512 ticks",
            "compte le temps attribué à cette ressource",
            "client_budget=2ms",
        );
        let text = b.text();
        assert!(
            !text.contains("error") && !text.contains("reject"),
            "{text}"
        );
        line(
            "wait0",
            "alertes de budget pendant chauffe et mesure",
            n,
            text.matches("budget:").count(),
            "alertes",
            "2 ms attribuées, alertes espacées",
            "les fils poursuivent leur travail",
            "client_budget=2ms",
        );
        let last: usize = b.client_side(R, "return Compteur");
        assert_eq!(last - first, 512 * n);
        assert_eq!(
            b.client.as_ref().unwrap().engine().snapshot()[0].threads as usize,
            n
        );
        let peak = mem(&b);
        stop(&b);
        Case {
            element: "wait0",
            side: "client",
            volume: n,
            unit: "fils",
            operations: n,
            setting: "client_budget (alerte)",
            effect: "ok",
        }
        .emit(
            &mut batches,
            Memory {
                before: Some(before),
                peak: Some(peak),
                after_stop: Some(mem(&b)),
                ..Default::default()
            },
        );
        healthy(&b);
    }
}

#[test]
#[ignore = "paliers"]
fn timers_limit() {
    for n in TIERS.into_iter().chain([100_000]) {
        let script = "Total=0; function Armer(n) local function fin() Total+=1 end for i=1,n do SetTimeout(1000,fin) end end";
        let mut pose = Vec::new();
        let mut wake = Vec::new();
        let mut memory = Memory::default();
        for _ in 0..5 {
            let b = client(script, Clock::manual());
            memory.before = Some(mem(&b));
            {
                let arm: mlua::Function = b.client_side(R, "return Armer");
                pose.push(time(|| arm.call::<()>(n).unwrap()));
            }
            let payload = mem(&b);
            memory.peak = Some(memory.peak.unwrap_or(0).max(payload));
            b.advance(999);
            assert_eq!(b.client_side::<usize>(R, "return Total"), 0);
            wake.push(time(|| b.advance(1)));
            b.round();
            assert_eq!(b.client_side::<usize>(R, "return Total"), n);
            assert_eq!(b.client.as_ref().unwrap().engine().snapshot()[0].threads, 0);
            stop(&b);
            memory.after_stop = Some(mem(&b));
            healthy(&b);
        }
        for (element, batches) in [
            ("minuterie_pose", &mut pose),
            ("minuterie_reveil", &mut wake),
        ] {
            Case {
                element,
                side: "client",
                volume: n,
                unit: "minuteries",
                operations: n,
                setting: "memory_max",
                effect: "ok",
            }
            .emit(batches, memory);
        }
    }
}

#[test]
#[ignore = "capacite"]
fn resources_capacity() {
    for n in [1, 10, 100, 1_000] {
        // Le filtre facultatif permet une mesure en processus neuf pour chaque effectif.
        if let Ok(choice) = std::env::var("MACCA_BENCH_COUNT") {
            let choice: usize = choice.parse().expect("effectif entier");
            assert!([1, 10, 100, 1_000].contains(&choice));
            if n != choice {
                continue;
            }
        }
        let mut b = Bench::with_clock(Clock::real());
        for i in 0..n {
            b.simple(&format!("sp-{i}"), "Pret=true", "");
        }
        let (before, resident_before) = memory_process();
        let code_before = executables_blocks();
        let t = time(|| b.launch_client_alone());
        let m = b.client.as_ref().unwrap().engine();
        let states = m.active_resources();
        assert_eq!(states.len(), n);
        let weak: Vec<_> = states
            .iter()
            .map(|r| {
                assert!(r.lua.globals().get::<bool>("Pret").unwrap());
                r.lua.weak()
            })
            .collect();
        drop(states);
        let peak = mem(&b);
        let mut ticks: Vec<_> = (0..1024).map(|_| time(|| b.round())).collect();
        let (peak_private, payload_resident) = memory_process();
        let payload_code = executables_blocks();
        assert!(peak <= n * 800 * 1024, "plus de 800 Kio Luau par état");
        if n == 1000
            && let (Some(base), Some(payload)) = (before, peak_private)
        {
            assert!(
                (payload.saturating_sub(base) as u64) <= 5_905_580_032,
                "plus de 5,5 Gio privés supplémentaires"
            );
        }
        let record: Vec<_> = (0..33)
            .map(|_| {
                time(|| {
                    std::hint::black_box(m.snapshot());
                })
            })
            .collect();
        let lines = m.snapshot();
        let show: Vec<_> = (0..33)
            .map(|_| {
                time(|| {
                    std::hint::black_box(crate::resmon::array(&lines));
                })
            })
            .collect();
        assert_eq!(crate::resmon::array(&lines).len(), n + 1);
        drop(lines);
        let end = time(|| {
            m.all_stop();
            b.rounds(2);
        });
        assert!(weak.iter().all(|w| w.try_upgrade().is_none()));
        let code_after = executables_blocks();
        if let (Some(base), Some(after)) = (code_before, code_after) {
            assert!(
                after <= base,
                "blocs de code encore engagés après arrêt : {after} > {base}"
            );
        }
        for (measure, value) in [
            ("blocs privés avec pages exécutables avant", code_before),
            ("blocs privés avec pages exécutables en charge", payload_code),
            (
                "blocs privés avec pages exécutables après arrêt",
                code_after,
            ),
        ] {
            if let Some(v) = value {
                line(
                    "ressources_demarrage",
                    measure,
                    n,
                    v,
                    "octets",
                    "mesure sur l'espace privé du banc",
                    "allocations engagées contenant du code natif",
                    "Luau JIT",
                );
            }
        }
        let memory = Memory {
            before: Some(0),
            peak: Some(peak),
            after_stop: Some(mem(&b)),
            private_before: before,
            peak_private,
            private_after: private(),
        };
        for (measure, value) in [
            ("résident avant", resident_before),
            ("résident en charge observé", payload_resident),
            ("résident après arrêt", memory_process().1),
        ] {
            if let Some(v) = value {
                line(
                    "ressources_demarrage",
                    measure,
                    n,
                    v,
                    "octets",
                    "1 000 états éprouvés",
                    "pages résidentes au point mesuré",
                    "resources",
                );
            }
        }
        for (element, batches, ops) in [
            ("ressources_demarrage", vec![t], n),
            ("ressources_tick", std::mem::take(&mut ticks), 1),
            ("ressources_arret", vec![end], n),
            ("resmon_releve", record, n),
            ("resmon_tableau", show, n),
        ] {
            Case {
                element,
                side: "client",
                volume: n,
                unit: "etats",
                operations: ops,
                setting: "resources",
                effect: "ok",
            }
            .emit(&mut batches.into_boxed_slice(), memory);
        }
        healthy(&b);
        drop(weak);
        drop(b);
        let (end_private, end_resident) = memory_process();
        for (measure, value) in [
            ("privé après destruction du banc", end_private),
            ("résident après destruction du banc", end_resident),
        ] {
            if let Some(v) = value {
                line(
                    "ressources_demarrage",
                    measure,
                    n,
                    v,
                    "octets",
                    "1 000 états éprouvés",
                    "banc et références faibles relâchés",
                    "resources",
                );
            }
        }
    }
}

#[test]
#[ignore = "capacite"]
fn diffusion_capacity() {
    for mode in ["diffusion_envoi", "diffusion_canal", "diffusion_proche"] {
        for n in [1, 10, 100, 1_000, 5_000] {
            let mut b = Bench::new();
            b.simple(
            R,
            "Vu=0; Nb=0; RegisterNetEvent('diff',function(i) Vu=i; Nb+=1 end); function Controle() return Vu,Nb end",
            match mode {
                "diffusion_canal" => "function Envoyer(i) TriggerClientEventInChannel('diff',0,'essai',i) end",
                "diffusion_proche" => "function Envoyer(i) TriggerClientEventNear('diff',0,0,0,0,2,i) end",
                _ => "function Envoyer(i) TriggerClientEvent('diff',-1,i) end",
            },
        );
            b.launch();
            let mut memory = Memory {
                before: Some(two_mem(&b)),
                private_before: private(),
                ..Default::default()
            };
            let mut pairs: Vec<_> = (1..n)
                .map(|_| b.socket.as_ref().unwrap().attach())
                .collect();
            for p in &mut pairs {
                p.send(
                    Target::Server,
                    Message::Arrival {
                        name: format!("essai{}", p.id()),
                        identifiers: vec![],
                    },
                )
                .unwrap();
            }
            b.round();
            assert_eq!(
                b.server
                    .as_ref()
                    .unwrap()
                    .engine()
                    .players_numbers()
                    .len(),
                n
            );
            for p in &mut pairs {
                while p.receive().is_some() {}
            }
            if mode == "diffusion_canal" {
                b.server_side::<()>(
                    R,
                    &format!("for i=1,{n} do assert(JoinPlayerChannel(i,'essai')) end"),
                );
            } else if mode == "diffusion_proche" {
                for i in 1..=n {
                    assert!(b.server.as_ref().unwrap().checked_position(
                        i as u32,
                        crate::world::Position {
                            instance: 0,
                            xyz: [1., 0., 0.]
                        }
                    ));
                }
            }
            // Bout témoin hors cible. Pour « tous » il est branché mais non admis.
            let mut monitor = b.socket.as_ref().unwrap().attach();
            if mode != "diffusion_envoi" {
                monitor
                    .send(
                        Target::Server,
                        Message::Arrival {
                            name: "témoin".into(),
                            identifiers: vec![],
                        },
                    )
                    .unwrap();
                b.round();
                let id = monitor.id();
                let instance = u32::from(mode == "diffusion_canal");
                assert!(b.server.as_ref().unwrap().checked_position(
                    id,
                    crate::world::Position {
                        instance,
                        xyz: [3., 0., 0.]
                    }
                ));
                if mode == "diffusion_canal" {
                    assert!(b.server_side::<bool>(
                        R,
                        &format!("return JoinPlayerChannel({id},'essai')")
                    ));
                }
                while monitor.receive().is_some() {}
            }
            let send: mlua::Function = b.server_side(R, "return Envoyer");
            let control: mlua::Function = b.client_side(R, "return Controle");
            let mut batches = Vec::with_capacity(128);
            for seq in 1..=128_i64 {
                batches.push(time(|| send.call::<()>(seq).unwrap()));
                if seq % 16 == 0 {
                    memory.peak_private = memory.peak_private.max(private());
                    memory.peak = memory.peak.max(Some(two_mem(&b)));
                }
                for p in &mut pairs {
                    let Some((Origin::Server, Message::Event { name, payload })) = p.receive()
                    else {
                        panic!("livraison {}", p.id())
                    };
                    assert_eq!(&*name, "diff");
                    let arguments = crate::msgpack::decode_arguments(&payload).unwrap();
                    assert_eq!(arguments.len(), 1);
                    assert_eq!(arguments[0].as_integer(), Some(seq));
                    assert!(p.receive().is_none());
                }
                b.round();
                assert_eq!(control.call::<(i64, i64)>(()).unwrap(), (seq, seq));
                assert!(monitor.receive().is_none(), "témoin hors cible livré");
            }
            drop((send, control));
            drop(monitor);
            drop(pairs);
            b.round();
            b.server.as_ref().unwrap().stop();
            b.client.as_ref().unwrap().stop();
            b.rounds(2);
            memory.after_stop = Some(two_mem(&b));
            memory.private_after = private();
            assert_eq!(memory.after_stop, Some(0));
            line(
                mode,
                "livraisons numérotées vérifiées",
                n,
                n * 128,
                "livraisons",
                "128 envois",
                "zéro perte, doublon ou livraison hors cible",
                "transport en mémoire",
            );
            Case {
                element: mode,
                side: "serveur",
                volume: n,
                unit: "joueurs",
                operations: 1,
                setting: "max_event",
                effect: "ok",
            }
            .emit(&mut batches, memory);
            healthy(&b);
        }
    }
}

fn weight(text: usize) -> usize {
    "bloc".len()
        + crate::msgpack::encoder_arguments(&[crate::ScriptValue::Text(vec![b'x'; text])])
            .unwrap()
            .len()
}

#[test]
#[ignore = "débits entrants et reprise après une rafale"]
fn entrant_rate() {
    for n in TIERS.into_iter().chain([199, 200, 201]) {
        let mut b = Bench::new();
        b.simple(
            R,
            "function Lot(n) for i=1,n do TriggerServerEvent('debit',i) end end",
            "N=0; RegisterNetEvent('debit',function() N+=1 end)",
        );
        b.launch();
        let send: mlua::Function = b.client_side(R, "return Lot");
        let ns = time(|| {
            send.call::<()>(n).unwrap();
            b.round();
        });
        let received_watch = b.server_side::<usize>(R, "return N");
        assert_eq!(received_watch, n.min(200));
        let l = b.text();
        assert_eq!(l.contains("too many events"), n > 200, "{l}");
        line(
            "debit_entrees",
            "reçus au serveur",
            n,
            received_watch,
            "messages",
            "rafale de 200",
            "excédent refusé et signalé",
            "events_burst=200",
        );
        Case {
            element: "debit_entrees",
            side: "client vers serveur",
            volume: n,
            unit: "envois consécutifs",
            operations: n,
            setting: "events_burst=200, events_per_second=50",
            effect: "ok",
        }
        .emit(&mut [ns], Memory::default());
        if n >= 200 {
            b.advance(20);
            send.call::<()>(2).unwrap();
            b.round();
            assert_eq!(b.server_side::<usize>(R, "return N"), received_watch + 1);
        }
    }
    // Trois messages de 128 Kio consomment exactement les 384 Kio de la rafale par défaut.
    let size = 131072 - (weight(131072) - 131072);
    let mut b = Bench::new();
    b.simple(
        R,
        &format!(
            "Bloc=string.rep('x',{size}); function Coup() TriggerServerEvent('bloc',Bloc) end"
        ),
        "N=0; RegisterNetEvent('bloc',function(s) N+=1 end)",
    );
    b.launch();
    let hit: mlua::Function = b.client_side(R, "return Coup");
    for _ in 0..4 {
        hit.call::<()>(()).unwrap();
    }
    b.round();
    assert_eq!(b.server_side::<usize>(R, "return N"), 3);
    assert!(b.text().contains("too many bytes"));
    b.advance(1000);
    hit.call::<()>(()).unwrap();
    b.round();
    assert_eq!(b.server_side::<usize>(R, "return N"), 4);
    line(
        "debit_octets",
        "octets acceptés avant refus",
        4,
        3 * 131072,
        "octets",
        "393 216 octets en rafale",
        "4e message refusé, une seconde rend 131 072 octets",
        "bytes_burst=393216, bytes_per_second=131072",
    );
}

#[test]
#[ignore = "frontieres"]
fn messages_boundary() {
    let default = 128 << 10;
    // Une chaîne de cette taille a un marqueur str32. Mesurer l'enveloppe avec le vrai codec.
    let exact = default - (weight(default) - default);
    for cap in [default, weight(1 << 20)] {
        for bytes in [
            exact - 1,
            exact,
            exact + 1,
            1_000_000,
            1 << 20,
            (1 << 20) + 1,
        ] {
            let mut b = Bench::new();
            b.settings.max_event = cap;
            b.simple(R, "Recus=0; Longueur=0; RegisterNetEvent('bloc',function(s) Recus+=1; Longueur=#s end)",
            "function Fabriquer(n) Bloc=string.rep('x',n) end; function Envoyer() TriggerClientEvent('bloc',1,Bloc) end");
            b.launch();
            let build: mlua::Function = b.server_side(R, "return Fabriquer");
            let send: mlua::Function = b.server_side(R, "return Envoyer");
            let mut memory = Memory {
                before: Some(two_mem(&b)),
                private_before: private(),
                ..Default::default()
            };
            let thread = weight(bytes);
            build.call::<()>(bytes).unwrap();
            let admitted = thread <= cap;
            let before: usize = b.client_side(R, "return Recus");
            // Réarmer le délai de l'alerte rare entre paliers. Un tour par message.
            b.advance(6000);
            let mut batches: Vec<_> = (0..12)
                .map(|_| {
                    time(|| {
                        send.call::<()>(()).unwrap();
                        b.round();
                    })
                })
                .collect();
            assert_eq!(
                b.client_side::<usize>(R, "return Recus") - before,
                if admitted { 12 } else { 0 }
            );
            let text = b.text();
            if admitted {
                assert_eq!(b.client_side::<usize>(R, "return Longueur"), bytes);
                assert!(
                    !text.contains("not sent") && !text.contains("error"),
                    "{text}"
                );
            } else {
                assert!(
                    text.contains(&format!("{thread} bytes, maximum {cap}")),
                    "{text}"
                );
            }
            memory.peak = Some(two_mem(&b));
            memory.peak_private = private();
            drop((build, send));
            b.server.as_ref().unwrap().stop();
            b.client.as_ref().unwrap().stop();
            b.rounds(2);
            memory.after_stop = Some(two_mem(&b));
            memory.private_after = private();
            assert_eq!(memory.after_stop, Some(0));
            Case {
                element: "message",
                side: "serveur_client",
                volume: thread,
                unit: "octets_fil",
                operations: 1,
                setting: &format!("max_event={cap}"),
                effect: if admitted { "ok" } else { "refus_taille" },
            }
            .emit(&mut batches, memory);
        }
    }
}

#[test]
#[ignore = "endurance"]
fn stops_endurance() {
    let b = client(
        "SetTimeout(3600000,function() end); AddEventHandler('x',function() end); RegisterCommand('vie',function() end); exports('lire',function() return 1 end)",
        Clock::manual(),
    );
    let m = b.client.as_ref().unwrap().engine();
    stop(&b);
    let refs = m.references_count();
    let cycles =
        std::env::var("MACCA_BENCH_CYCLES").map_or(1000, |s| s.parse().expect("nombre de cycles"));
    assert!(matches!(cycles, 1000 | 5000));
    let mut batches = Vec::with_capacity(cycles);
    let private_base = private();
    let mut peak = 0;
    let mut first = Vec::with_capacity(100);
    let mut last = Vec::with_capacity(100);
    for i in 0..cycles {
        let t = Instant::now();
        m.start(R).unwrap();
        let opening = t.elapsed();
        peak = peak.max(mem(&b));
        let w = m.active(R).unwrap().lua.weak();
        let closing = time(|| {
            m.stop(R);
            b.rounds(2);
        });
        batches.push(opening.as_nanos() as u64 + closing);
        assert!(w.try_upgrade().is_none());
        assert!(m.snapshot().is_empty() && m.commands_names().is_empty());
        assert_eq!(m.references_count(), refs);
        if (50..150).contains(&i) {
            first.extend(private());
        }
        if (900..1000).contains(&i) {
            last.extend(private());
        }
        if [1, 10, 100, 250, 500, 750, 1000, 2000, 3000, 4000, 5000].contains(&(i + 1))
            && let Some(v) = private()
        {
            line(
                "redemarrage",
                "privé au point de contrôle",
                i + 1,
                v,
                "octets",
                "cycles après arrêt",
                "dérive mesurée en processus vivant",
                "memory_max",
            );
        }
        healthy(&b);
    }
    let median = |v: &mut [usize]| {
        v.sort_unstable();
        v.get(v.len() / 2).copied()
    };
    let (a, z) = (median(&mut first), median(&mut last));
    Case {
        element: "redemarrage",
        side: "client",
        volume: cycles,
        unit: "cycles_successifs",
        operations: 1,
        setting: "memory_max",
        effect: "ok",
    }
    .emit(
        &mut batches,
        Memory {
            before: Some(0),
            peak: Some(peak),
            after_stop: Some(mem(&b)),
            private_before: private_base,
            private_after: private(),
            ..Default::default()
        },
    );
    if let (Some(a), Some(z)) = (a, z) {
        for (measure, bytes) in [
            ("médiane privée après arrêt cycles 51–150", a),
            ("médiane privée après arrêt cycles 901–1000", z),
        ] {
            line(
                "redemarrage",
                measure,
                1000,
                bytes,
                "octets",
                "dérive ≤ 8 Mio",
                "écart mesuré après chauffe",
                "memory_max",
            );
        }
        assert!(z.saturating_sub(a) <= 8 << 20, "plateau privé {a} -> {z}");
    }
}

#[test]
#[ignore = "endurance murale, dix minutes ou une heure"]
fn running_endurance() {
    let mut b = Bench::with_clock(Clock::real());
    b.host.silence();
    b.simple(
        R,
        r#"
        N, Recus, EnOrdre = 0, 0, true
        RegisterNetEvent('rep', function(sequence)
            Recus += 1
            if Recus ~= sequence then EnOrdre = false end
        end)
        CreateThread(function()
            while true do
                N += 1
                local t = {N}
                if t[1] % 60 == 0 then TriggerServerEvent('tic', t[1] / 60) end
                Wait(0)
            end
        end)
    "#,
        "RegisterNetEvent('tic',function(sequence) TriggerClientEvent('rep',source,sequence) end)",
    );
    b.launch();
    let n_initial: usize = b.client_side(R, "return N");
    let r_initial: usize = b.client_side(R, "return Recus");
    let before = two_mem(&b);
    let mut peak = before;
    let start = Instant::now();
    let minutes: usize =
        std::env::var("MACCA_BENCH_MINUTES").map_or(60, |s| s.parse().expect("durée en minutes"));
    assert!(matches!(minutes, 10 | 60));
    let step = Duration::from_micros(16_667);
    let mut next = start;
    let mut batches = Vec::with_capacity(220_000);
    let mut plateaus = Vec::with_capacity(60);
    let mut minute_start = 0;
    while start.elapsed() < Duration::from_secs(minutes as u64 * 60) {
        batches.push(time(|| b.round()));
        // Le dernier tour peut commencer juste avant la borne. Le dernier échantillon est émis après la boucle.
        let elapsed_minutes = start.elapsed().as_secs() / 60;
        if elapsed_minutes > plateaus.len() as u64 {
            assert_eq!(
                elapsed_minutes,
                plateaus.len() as u64 + 1,
                "prélèvement minute sauté"
            );
            let heap = two_mem(&b);
            peak = peak.max(heap);
            plateaus.push(private());
            Case {
                element: "endurance_minute",
                side: "client_serveur",
                volume: plateaus.len(),
                unit: "minutes_ecoulees",
                operations: 1,
                setting: "cadence cible 16667 us",
                effect: "ok",
            }
            .emit(
                &mut batches[minute_start..],
                Memory {
                    peak: Some(heap),
                    peak_private: plateaus.last().copied().flatten(),
                    ..Default::default()
                },
            );
            minute_start = batches.len();
            healthy(&b);
        }
        next += step;
        let end = Instant::now();
        if end < next {
            std::thread::sleep(next - end);
        } else {
            next = end;
        }
    }
    if minute_start < batches.len() && plateaus.len() < minutes {
        let heap = two_mem(&b);
        peak = peak.max(heap);
        plateaus.push(private());
        Case {
            element: "endurance_minute",
            side: "client_serveur",
            volume: plateaus.len(),
            unit: "minutes_ecoulees",
            operations: 1,
            setting: "cadence cible 16667 us",
            effect: "ok",
        }
        .emit(
            &mut batches[minute_start..],
            Memory {
                peak: Some(heap),
                peak_private: plateaus.last().copied().flatten(),
                ..Default::default()
            },
        );
    }
    line(
        "endurance_tick",
        "tours réellement exécutés",
        minutes,
        batches.len(),
        "ticks",
        "50 Hz minimum en moyenne",
        "cadence contrôlée",
        "cible 16 667 µs",
    );
    line(
        "endurance_tick",
        "durée murale",
        minutes,
        start.elapsed().as_millis(),
        "ms",
        "durée demandée",
        "temps réel",
        "cible 16 667 µs",
    );
    let n: usize = b.client_side(R, "return N");
    assert_eq!(n - n_initial, batches.len());
    let sent = n / 60 - n_initial / 60;
    // Vider les événements déjà émis sans créer un nouveau tour du producteur.
    b.server.as_ref().unwrap().receive();
    b.client.as_ref().unwrap().engine().receive_messages();
    let received_watch: usize = b.client_side(R, "return Recus");
    assert_eq!(received_watch - r_initial, sent);
    assert!(b.client_side::<bool>(R, "return EnOrdre"));
    line(
        "endurance_tick",
        "réponses contrôlées",
        minutes,
        sent,
        "messages",
        "un aller-retour tous les 60 ticks",
        "chaque réponse comptée",
        "transport en mémoire",
    );
    assert!(
        batches.len() >= 50 * 60 * minutes,
        "cadence moyenne inférieure au seuil proposé de 50 Hz"
    );
    assert!(plateaus.len() == minutes, "prélèvements minute manquants");
    let a = plateaus.get(4).copied().flatten();
    let z = plateaus.last().copied().flatten();
    stop(&b);
    b.server.as_ref().unwrap().stop();
    b.client.as_ref().unwrap().stop();
    b.rounds(2);
    Case {
        element: "endurance_tick",
        side: "client_serveur",
        volume: minutes,
        unit: "minutes",
        operations: 1,
        setting: "deux moteurs sur le fil du banc à 16667 us",
        effect: "ok",
    }
    .emit(
        &mut batches,
        Memory {
            before: Some(before),
            peak: Some(peak),
            after_stop: Some(two_mem(&b)),
            private_before: None,
            private_after: private(),
            ..Default::default()
        },
    );
    if let (Some(a), Some(z)) = (a, z) {
        assert!(z.saturating_sub(a) <= 16 << 20, "dérive privée {a} -> {z}");
    }
    healthy(&b);
}

// Passe de correction distincte des chronos pour ne pas facturer le comptage par identité.
#[test]
#[ignore = "capacite"]
fn identities_capacity() {
    let b = client(
        r#"
        Visites, Feux = {}, {}
        for i=1,10000 do
            local id=i; Visites[id]=0
            CreateThread(function() while true do Visites[id]+=1; Wait(0) end end)
        end
        for i=1,100000 do
            local id=i; Feux[id]=0
            SetTimeout(1000,function() Feux[id]+=1 end)
        end
        function Verifier(compteurs,n,attendu)
            for i=1,n do if compteurs[i]~=attendu then return false end end
            return true
        end
    "#,
        Clock::manual(),
    );
    // Lancer_client_seul a exécuté le premier tick. La date logique est encore zéro.
    assert!(b.client_side::<bool>(
        R,
        "return Verifier(Visites,10000,1) and Verifier(Feux,100000,0)"
    ));
    b.advance(999);
    b.advance(1);
    b.round();
    assert!(b.client_side::<bool>(
        R,
        "return Verifier(Visites,10000,4) and Verifier(Feux,100000,1)"
    ));
    line(
        "wait0",
        "fils identifiés contrôlés sur 4 ticks",
        10000,
        10000,
        "fils",
        "4 reprises par fil",
        "aucune identité perdue ou doublée",
        "Wait(0)",
    );
    line(
        "minuterie_reveil",
        "identités déclenchées une seule fois",
        100000,
        100000,
        "minuteries",
        "0 avant et 1 après échéance",
        "aucune perte ni doublon",
        "SetTimeout(1000)",
    );
    stop(&b);
    healthy(&b);
}
