-- Authors : Macca
-- Date    : 2026-12-11
-- Desc    : l'heure, la météo, la densité et la police communes, gardées par le serveur et redites aux joueurs ; des commandes et
--           des exports pour les changer

local DAY_MS = 24 * 60 * 60 * 1000

-- L'heure du jeu (ms depuis minuit) au moment `anchor` (GetGameTimer du serveur).
local world = { anchor = 0, dayMs = 0, minuteMs = 2000, weather = 'AM_Sunny', peds = 100, vehicles = 100, wanted = 0 }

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

local function send(target)
    local state = { dayMs = nowMs(), minuteMs = world.minuteMs, weather = world.weather, peds = world.peds, vehicles = world.vehicles, wanted = world.wanted }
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

-- Le plus d'étoiles : de 0 (jamais de police) à 6 ; -1, comme le jeu seul.
local function clampWanted(n)
    n = math.floor(tonumber(n) or 0)
    if n < -1 then return -1 end
    if n > 6 then return 6 end
    return n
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

-- exports['macca-world']:SetDensity(passants, véhicules) : en pour cent, 100 celle du jeu.
exports('SetDensity', function(peds, vehicles)
    world.peds, world.vehicles = clampPercent(peds), clampPercent(vehicles or peds)
    send(-1)
end)

-- exports['macca-world']:SetMaxWantedLevel(étoiles) : 0, la police ne poursuit personne ; -1, comme le jeu seul.
exports('SetMaxWantedLevel', function(stars)
    world.wanted = clampWanted(stars)
    send(-1)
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
        print('population <passants en %> [véhicules en %] (100 : la population du jeu, 0 : aucune)')
        return
    end
    world.peds, world.vehicles = clampPercent(args[1]), clampPercent(args[2] or args[1])
    send(-1)
    print(('densité : passants %d %%, véhicules %d %%'):format(world.peds, world.vehicles))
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
    world.peds, world.vehicles = clampPercent(Config.PedDensity), clampPercent(Config.VehicleDensity)
    world.wanted = clampWanted(Config.MaxWantedLevel)
    local dayMs = parseHour(Config.Hour)
    if not dayMs then
        print(('world_hour illisible (« %s ») : midi'):format(Config.Hour))
        dayMs = 12 * 3600000
    end
    setDay(dayMs)
    print(('monde commun : %s, une minute du jeu en %d ms, %s, passants %d %%, véhicules %d %%, recherche %d au plus'):format(
        Config.Hour, world.minuteMs, world.weather, world.peds, world.vehicles, world.wanted))
    while true do
        Wait(Config.ResendMs)
        send(-1)
    end
end)
