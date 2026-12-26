//! Les données synthétiques des bancs, dans un dossier rangé comme le `data` du serveur et refait à chaque passage :
//! `bench-pulse` fait battre le serveur et répond au banc, `bench-0001`… posent ce que pose une ressource ordinaire,
//! `bench-traffic` porte la charge du banc réseau. Les envois portent `os.clock()`, d'où un robot tire leur âge.

use std::path::{Path, PathBuf};

/// Le fichier qui marque un dossier fait par le banc : seul un dossier qui le porte est effacé pour être refait.
const MARK: &str = ".macca-bench";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Profile {
    Idle,
    Load,
}

impl Profile {
    pub fn read(text: &str) -> Option<Profile> {
        match text {
            "idle" => Some(Profile::Idle),
            "load" => Some(Profile::Load),
            _ => None,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Profile::Idle => "idle",
            Profile::Load => "load",
        }
    }
}

/// Le nom de la ressource synthétique `i` (de 1 à n).
pub fn name(i: usize) -> String {
    format!("bench-{i:04}")
}

/// Refait `parent\<under_folder>` : effacé seulement s'il porte la marque du banc, refusé s'il existe sans elle.
fn new_folder(parent: &Path, under_folder: &str) -> Result<PathBuf, String> {
    let d = parent.join(under_folder);
    if d.exists() {
        if !d.join(MARK).is_file() {
            return Err(format!(
                "{} existe et n'a pas été fait par le banc (pas de {MARK}) : rien n'est effacé",
                d.display()
            ));
        }
        std::fs::remove_dir_all(&d).map_err(|e| format!("{} : {e}", d.display()))?;
    }
    std::fs::create_dir_all(&d).map_err(|e| format!("{} : {e}", d.display()))?;
    write(&d, MARK, "Dossier fait par macca-bench : effacé et refait à chaque passage.\n")?;
    Ok(d)
}

fn write(d: &Path, path: &str, text: &str) -> Result<(), String> {
    let f = d.join(path);
    if let Some(parent) = f.parent() {
        std::fs::create_dir_all(parent).map_err(|e| format!("{} : {e}", parent.display()))?;
    }
    std::fs::write(&f, text).map_err(|e| format!("{} : {e}", f.display()))
}

const MANIFEST: &str = "version '1.0.0'\n\nserver_script 'sv.lua'\n";

const PULSE: &str = "-- macca-bench : le pouls. Le fil fait battre le serveur à chaque pas de sa cadence ; bench_ping écrit
-- « pong » quand les commandes données avant elle sont finies ; bench_kvp <n> fait n écritures de SetResourceKvp
-- (sur 1 000 clés au plus).
--
-- Le retard des battements, vu du script (9/12/2026) : le fil note l'heure (os.clock) de chaque reprise ;
-- bench_pulse_reset repart de zéro, bench_pulse_stats <pas en ms> écrit le retard de chaque reprise sur la grille du
-- serveur (départ + k x pas). La grille n'est pas connue du script : sa phase est prise juste après le plus grand
-- creux entre les phases des reprises (la reprise la moins en retard compte pour zéro).
local pings = 0
local heures, reprises, PLACES = {}, 0, 6000
CreateThread(function()
    while true do
        Wait(0)
        reprises = reprises + 1
        heures[(reprises - 1) % PLACES + 1] = os.clock()
    end
end)
RegisterCommand('bench_pulse_reset', function()
    reprises = 0
end, true)
RegisterCommand('bench_pulse_stats', function(source, args)
    local pas = (tonumber(args[1]) or 20) / 1000
    local n = math.min(reprises, PLACES)
    if n < 10 then
        print('pulse_stats n=' .. n)
        return
    end
    local phases = {}
    for i = 1, n do
        phases[i] = heures[i] % pas
    end
    table.sort(phases)
    local debut, creux = phases[1], phases[1] + pas - phases[n]
    for i = 2, n do
        local e = phases[i] - phases[i - 1]
        if e > creux then
            creux, debut = e, phases[i]
        end
    end
    local retards = {}
    for i = 1, n do
        retards[i] = (phases[i] - debut) % pas
    end
    table.sort(retards)
    local function q(p)
        return retards[math.max(1, math.ceil(p * n))] * 1000
    end
    print(string.format('pulse_stats n=%d p50=%.3f p95=%.3f p99=%.3f max=%.3f', n, q(0.5), q(0.95), q(0.99),
        retards[n] * 1000))
end, true)
RegisterCommand('bench_ping', function()
    pings = pings + 1
    print('pong ' .. pings)
end, true)
RegisterCommand('bench_kvp', function(source, args)
    local n = tonumber(args[1]) or 100
    for i = 1, n do
        SetResourceKvp('bench:' .. (i % 1000), 'value ' .. i)
    end
end, true)
";

const SHARED: &str = "local NAME = GetCurrentResourceName()
local count, beats, received = 0, 0, 0

RegisterNetEvent(NAME .. ':request', function(value)
    received = received + 1
end)
AddEventHandler('bench:local:{group}', function(data)
    count = count + 1
end)
AddEventHandler('onResourceStart', function(name)
    if name == NAME then
        count = 0
    end
end)
AddEventHandler('onResourceStop', function(name)
    if name == NAME then
        count = -1
    end
end)
AddEventHandler('playerJoining', function()
    received = received + 1
end)
AddEventHandler('playerDropped', function()
    received = received + 1
end)
RegisterCommand('bench_{i}', function(source, args)
    count = 0
end, true)
exports('read', function()
    return count
end)
exports('add', function(k)
    count = count + k
    return count
end)
";

const AT_WORK: &str = "
CreateThread(function()
    Wait({offset})
    while true do
        beats = beats + 1
        local other = exports['{voisine}']:read()
        TriggerEvent('bench:local:{target}', { n = beats, from = NAME, other = other })
        if beats % 10 == 0 then
            GlobalState[NAME] = { n = beats, t = os.clock() }
        end
        if beats % 30 == 0 then
            TriggerClientEvent(NAME .. ':update', -1, os.clock(), beats, NAME)
        end
        Wait(1000)
    end
end)

local function rearm()
    count = count + 1
    SetTimeout(500, rearm)
end
SetTimeout({decalage2}, rearm)
";

const AT_REST: &str = "
CreateThread(function()
    while true do
        Wait(3600000)
    end
end)
";

/// Le code d'une ressource synthétique.
fn code(i: usize, n: usize, profile: Profile) -> String {
    let groups = (n / 5).max(1);
    let group = (i - 1) / 5 % groups;
    let mut text = format!(
        "-- macca-bench : la ressource synthétique {} (profil « {} »).\n",
        name(i),
        profile.name()
    );
    text.push_str(&SHARED.replace("{group}", &group.to_string()).replace("{i}", &format!("{i:04}")));
    match profile {
        Profile::Idle => text.push_str(AT_REST),
        Profile::Load => text.push_str(
            &AT_WORK
                .replace("{decalage2}", &(i * 53 % 500).to_string())
                .replace("{offset}", &(i * 37 % 1000).to_string())
                .replace("{voisine}", &name(i % n + 1))
                .replace("{target}", &((group + 1) % groups).to_string()),
        ),
    }
    text
}

/// Le dossier des bancs `resources` et `program` : le pouls et `n` ressources synthétiques.
pub fn resources(parent: &Path, n: usize, profile: Profile) -> Result<PathBuf, String> {
    let d = new_folder(parent, &format!("ressources-{n}-{}", profile.name()))?;
    write(
        &d,
        "server.cfg",
        &format!(
            "# macca-bench : {n} ressource(s) synthétique(s), profil « {} ».\nensure bench-pulse\nensure [bench]\n",
            profile.name()
        ),
    )?;
    write(&d, "resources/[bench]/bench-pulse/manifest.lua", MANIFEST)?;
    write(&d, "resources/[bench]/bench-pulse/sv.lua", PULSE)?;
    for i in 1..=n {
        let r = name(i);
        write(&d, &format!("resources/[bench]/{r}/manifest.lua"), MANIFEST)?;
        write(&d, &format!("resources/[bench]/{r}/sv.lua"), &code(i, n, profile))?;
    }
    Ok(d)
}

const TRAFFIC: &str = "-- macca-bench : la charge du banc réseau (celle du banc de l'étude du 5/12), par seconde :
-- 10 événements à tous (corps de 128 octets), 2 de proximité (100 m), 1 de canal (10 % des joueurs), 2 écritures
-- de la même clé de GlobalState ; et la réponse à chaque demande d'un robot. Chaque envoi porte os.clock() en premier.
local body = string.rep('x', 128)
local k = 0
CreateThread(function()
    while true do
        Wait(100)
        k = k + 1
        TriggerClientEvent('bench:pose', -1, os.clock(), k, body)
        if k % 5 == 0 then
            TriggerClientEventNear('bench:near', 0, 0.0, 0.0, 0.0, 100.0, os.clock(), k)
        end
        if k % 10 == 0 then
            TriggerClientEventInChannel('bench:radio', 0, 'radio', os.clock(), k)
            GlobalState.bench_light = { t = os.clock(), colour = 'red' }
            GlobalState.bench_light = { t = os.clock(), colour = 'green' }
        end
    end
end)
AddEventHandler('playerJoining', function()
    local player = source
    if player % 10 == 0 then
        JoinPlayerChannel(player, 'radio')
    end
end)
RegisterNetEvent('bench:request', function(t)
    TriggerClientEvent('bench:reply', source, t)
end)
";

/// Le dossier du banc réseau : le pouls et la ressource de charge.
pub fn network(parent: &Path) -> Result<PathBuf, String> {
    let d = new_folder(parent, "reseau")?;
    write(&d, "server.cfg", "# macca-bench : le banc réseau.\nensure bench-pulse\nensure bench-traffic\n")?;
    write(&d, "resources/[bench]/bench-pulse/manifest.lua", MANIFEST)?;
    write(&d, "resources/[bench]/bench-pulse/sv.lua", PULSE)?;
    write(&d, "resources/[bench]/bench-traffic/manifest.lua", MANIFEST)?;
    write(&d, "resources/[bench]/bench-traffic/sv.lua", TRAFFIC)?;
    Ok(d)
}

const RADIO: &str = "-- macca-bench : tous sur la même radio, où chacun peut parler.
AddEventHandler('playerJoining', function()
    AddPlayerToVoiceChannel(source, 'bench')
end)
";

/// Le dossier du banc des voix : un serveur ouvert à ce PC seulement, et une radio commune.
pub fn voices(parent: &Path, port: u16, players: usize) -> Result<PathBuf, String> {
    let d = new_folder(parent, "voix")?;
    let settings = format!("set network_bindAddress \"127.0.0.1\"\nset network_port {port}\nset network_maxPlayers {players}\nset network_attemptsBurst 0\nset web_content 0\nsetr voice_enabled 1\n");
    write(&d, "server.cfg", &format!("# macca-bench : le banc des voix.\n{settings}ensure bench-radio\n"))?;
    write(&d, "resources/bench-radio/manifest.lua", MANIFEST)?;
    write(&d, "resources/bench-radio/sv.lua", RADIO)?;
    Ok(d)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resources_code() {
        // La 7e de 10 : groupe 1 (6 à 10), elle déclenche le groupe 0 (1 à 5) et lit la 8e.
        let c = code(7, 10, Profile::Load);
        assert!(c.contains("AddEventHandler('bench:local:1'") && c.contains("TriggerEvent('bench:local:0'"), "{c}");
        assert!(c.contains("exports['bench-0008']") && c.contains("'bench_0007'") && c.contains("Wait(259)"), "{c}");
        for rest in ["{group}", "{i}", "{decalage", "{voisine}", "{target}"] {
            assert!(!c.contains(rest), "{rest} : {c}");
        }
        assert!(code(10, 10, Profile::Load).contains("exports['bench-0001']"));
        assert!(code(3, 3, Profile::Idle).contains("Wait(3600000)"));
    }
}
