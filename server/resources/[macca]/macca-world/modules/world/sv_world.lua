-- Authors : Macca
-- Date    : 2026-12-11
-- Desc    : l'heure, la météo et la police communes, gardées par le serveur et redites aux joueurs ; la densité de la population
--           (population_*Density, que le pont de chaque joueur pose) ; des commandes et des exports pour les changer

local DAY_MS = 24 * 60 * 60 * 1000

-- L'heure du jeu (ms depuis minuit) au moment `anchor` (GetGameTimer du serveur).
local world = { anchor = 0, dayMs = 0, minuteMs = 2000, weather = 'AM_Sunny', wanted = 0,
    reports = -1, dispatch = -1, cops = 1, police = 1 }

-- « 12 » ou « 12:30 » en ms depuis minuit ; nil si illisible.
local function parseHour(text)
    local h, m = tostring(text):match('^%s*(%d+)%s*:?%s*(%d*)%s*$')
    h, m = tonumber(h), tonumber(m) or 0
    if not h or h > 23 or m > 59 then return nil end
    return h * 3600000 + m * 60000
end

local function nowMs()
    if world.minuteMs == 0 then return world.dayMs end
    return math.floor(world.dayMs + (GetGameTimer() - world.anchor) * 60000 / world.minuteMs) % DAY_MS
end

-- Un réglage de la police : 1 comme le jeu, 0 coupé ; -1 suit le plafond.
local function follows(n)
    if n == 1 then return true end
    if n == 0 then return false end
    return world.wanted ~= 0
end

-- La police telle que les joueurs l'appliquent : « sans police » (world_police 0) l'emporte sur le reste.
local function police()
    local on = world.police ~= 0
    return {
        wanted = on and world.wanted or 0,
        reports = on and follows(world.reports),
        dispatch = on and follows(world.dispatch),
        cops = on and world.cops ~= 0,
    }
end

local function send(target)
    local p = police()
    local state = { dayMs = nowMs(), minuteMs = world.minuteMs, weather = world.weather,
        wanted = p.wanted, reports = p.reports, dispatch = p.dispatch, cops = p.cops }
    TriggerClientEvent('macca-world:client:state', target, state)
end

local function setDay(dayMs)
    world.dayMs, world.anchor = dayMs % DAY_MS, GetGameTimer()
end

local function clampPercent(n)
    n = math.floor(tonumber(n) or 100)
    if n < 0 then return 0 end
    if n > 100 then return 100 end
    return n
end

-- La densité de la population, en pour cent : une seule famille de réglages, population_*Density (de 0 à 1), redite à chaque joueur ;
-- son pont la pose par le moteur et coupe ce qui vaut 0. Les garées ne changent que si on les donne : elles font partie du décor, et
-- couper la circulation les faisait disparaître à l'approche du joueur.
local function setDensity(peds, vehicles, parked)
    peds, vehicles = clampPercent(peds), clampPercent(vehicles or peds)
    SetConvarReplicated('population_pedDensity', ('%.2f'):format(peds / 100))
    SetConvarReplicated('population_vehicleDensity', ('%.2f'):format(vehicles / 100))
    if parked then
        parked = clampPercent(parked)
        SetConvarReplicated('population_parkedVehicleDensity', ('%.2f'):format(parked / 100))
    end
    return peds, vehicles, parked
end

-- Le plus d'étoiles : de 0 (jamais de police) à 6 ; -1, comme le jeu seul.
local function clampWanted(n)
    n = math.floor(tonumber(n) or 0)
    if n < -1 then return -1 end
    if n > 6 then return 6 end
    return n
end

-- true ou 1 : comme le jeu ; false ou 0 : coupé ; nil ou -1 : suit le plafond.
local function switch(v)
    if v == true then return 1 end
    if v == false then return 0 end
    local n = math.floor(tonumber(v) or -1)
    if n > 0 then return 1 end
    if n == 0 then return 0 end
    return -1
end

-- exports['macca-world']:SetTime(heure, minute)
exports('SetTime', function(hour, minute)
    local dayMs = parseHour(('%s:%s'):format(hour, minute or 0))
    if not dayMs then return false end
    setDay(dayMs)
    send(-1)
    return true
end)

-- exports['macca-world']:GetTime() : heure, minute, seconde du jeu.
exports('GetTime', function()
    local ms = nowMs()
    return ms // 3600000, (ms // 60000) % 60, (ms // 1000) % 60
end)

-- exports['macca-world']:SetTimeScale(ms) : une minute du jeu en ms réelles, 0 arrête l'heure.
exports('SetTimeScale', function(minuteMs)
    setDay(nowMs())
    world.minuteMs = math.max(0, math.floor(tonumber(minuteMs) or 2000))
    send(-1)
end)

-- exports['macca-world']:SetWeather('AM_Rain')
exports('SetWeather', function(name)
    if type(name) ~= 'string' or name == '' then return false end
    world.weather = name
    send(-1)
    return true
end)

exports('GetWeather', function()
    return world.weather
end)

-- exports['macca-world']:SetDensity(passants, véhicules, garées) : en pour cent, 100 celle du jeu (population_*Density) ; sans la troisième,
-- les voitures garées restent comme elles sont.
exports('SetDensity', function(peds, vehicles, parked)
    setDensity(peds, vehicles, parked)
end)

-- exports['macca-world']:SetMaxWantedLevel(étoiles) : 0, la police ne poursuit personne ; -1, comme le jeu seul.
exports('SetMaxWantedLevel', function(stars)
    world.wanted = clampWanted(stars)
    send(-1)
end)

-- exports['macca-world']:SetPolice(false) : sans police du tout ; true : les autres réglages reprennent.
exports('SetPolice', function(on)
    world.police = (on == false or tonumber(on) == 0) and 0 or 1
    send(-1)
end)

-- exports['macca-world']:SetPoliceReports(false) : ni radio de la police ni « Crime signalé » ; nil, comme le plafond.
exports('SetPoliceReports', function(on)
    world.reports = switch(on)
    send(-1)
end)

-- exports['macca-world']:SetPoliceDispatch(false) : aucun renfort envoyé aux joueurs ; nil, comme le plafond.
exports('SetPoliceDispatch', function(on)
    world.dispatch = switch(on)
    send(-1)
end)

-- exports['macca-world']:SetRandomCops(false) : aucun policier dans les rues.
exports('SetRandomCops', function(on)
    world.cops = (on == false or tonumber(on) == 0) and 0 or 1
    send(-1)
end)

-- exports['macca-world']:GetPolice() : ce que les joueurs appliquent (plafond, radio, renforts, policiers des rues).
exports('GetPolice', function()
    return police()
end)

RegisterCommand('time', function(_, args)
    local dayMs = parseHour(args[1] or '')
    if not dayMs then
        print('time <heure> ou time <heure:minute>')
        return
    end
    setDay(dayMs)
    send(-1)
    print(('heure du jeu : %s'):format(args[1]))
end, true)

RegisterCommand('timescale', function(_, args)
    local minuteMs = tonumber(args[1])
    if not minuteMs or minuteMs < 0 then
        print('timescale <ms réelles par minute du jeu> (2000 comme le jeu, 0 arrête l\'heure)')
        return
    end
    setDay(nowMs())
    world.minuteMs = math.floor(minuteMs)
    send(-1)
    print(('une minute du jeu : %d ms'):format(world.minuteMs))
end, true)

RegisterCommand('weather', function(_, args)
    if not args[1] then
        print(('weather <nom> (%s…)'):format(table.concat(Config.Weathers, ', ')))
        return
    end
    world.weather = args[1]
    send(-1)
    print(('météo : %s'):format(world.weather))
end, true)

RegisterCommand('population', function(_, args)
    if not args[1] then
        print('population <passants en %> [véhicules en %] [garées en %] (100 : la population du jeu, 0 : aucune)')
        return
    end
    local peds, vehicles, parked = setDensity(args[1], args[2], args[3])
    print(('densité : passants %d %%, véhicules %d %%, garées %s (population_*Density)'):format(peds, vehicles,
        parked and parked .. ' %' or 'inchangées'))
end, true)

RegisterCommand('wanted', function(_, args)
    if not tonumber(args[1]) then
        print('wanted <étoiles au plus> (0 : la police ne poursuit personne, -1 : comme le jeu seul)')
        return
    end
    world.wanted = clampWanted(args[1])
    send(-1)
    print(('niveau de recherche au plus : %d'):format(world.wanted))
end, true)

RegisterCommand('police', function(_, args)
    if args[1] ~= '0' and args[1] ~= '1' then
        print('police <0|1> (0 : sans police du tout ; 1 : selon world_maxWantedLevel, world_policeReports, world_policeDispatch, world_randomCops)')
        return
    end
    world.police = tonumber(args[1])
    send(-1)
    local p = police()
    print(('police : plafond %d, radio %s, renforts %s, policiers des rues %s'):format(p.wanted, tostring(p.reports), tostring(p.dispatch), tostring(p.cops)))
end, true)

-- Un joueur qui arrive, ou dont la ressource redémarre, reçoit le monde tout de suite.
AddEventHandler('playerJoining', function()
    send(source)
end)

RegisterNetEvent('macca-world:server:ask', function()
    send(source)
end)

CreateThread(function()
    world.minuteMs = Config.MinuteMs
    world.weather = Config.Weather
    -- Un vieux réglage (world_pedDensity, world_vehicleDensity) : redit une fois en population_*Density.
    if Config.PedDensity or Config.VehicleDensity then
        local peds, vehicles = setDensity(Config.PedDensity or 100, Config.VehicleDensity or Config.PedDensity or 100)
        print(('world_pedDensity, world_vehicleDensity : redits en population_*Density (passants %d %%, véhicules %d %%)'):format(peds, vehicles))
    end
    world.wanted = clampWanted(Config.MaxWantedLevel)
    world.reports, world.dispatch = switch(Config.PoliceReports), switch(Config.PoliceDispatch)
    world.cops = Config.RandomCops == 0 and 0 or 1
    world.police = Config.Police == 0 and 0 or 1
    local dayMs = parseHour(Config.Hour)
    if not dayMs then
        print(('world_hour illisible (« %s ») : midi'):format(Config.Hour))
        dayMs = 12 * 3600000
    end
    setDay(dayMs)
    local p = police()
    print(('monde commun : %s, une minute du jeu en %d ms, %s, recherche %d au plus, radio %s, renforts %s, policiers des rues %s'):format(
        Config.Hour, world.minuteMs, world.weather, p.wanted, tostring(p.reports), tostring(p.dispatch), tostring(p.cops)))
    while true do
        Wait(Config.ResendMs)
        send(-1)
    end
end)
