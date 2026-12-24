-- Authors : Macca
-- Date    : 2026-12-11
-- Desc    : the shared time, weather and police, kept by the server and told to the players; the density of the population
--           (population_*Density, set by the bridge of each player); commands and exports to change them

local DAY_MS = 24 * 60 * 60 * 1000

-- The time of the game (ms since midnight) at the moment `anchor` (GetGameTimer of the server).
local world = { anchor = 0, dayMs = 0, minuteMs = 2000, weather = 'AM_Sunny', wanted = 0,
    reports = -1, dispatch = -1, cops = 1, police = 1 }

-- "12" or "12:30" in ms since midnight; nil when it cannot be read.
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

-- A setting of the police: 1 as in the game, 0 off; -1 follows the most stars.
local function follows(n)
    if n == 1 then return true end
    if n == 0 then return false end
    return world.wanted ~= 0
end

-- The police as the players apply it: "no police" (world_police 0) wins over the rest.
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

-- The density of the population, in percent: one family of settings, population_*Density (from 0 to 1), told to each player, whose
-- bridge sets it and turns off what is at 0. Parked vehicles only change when they are given: they are part of the scenery, and
-- cutting the traffic made them vanish as the player came near.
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

-- The most stars: from 0 (never any police) to 6; -1, as in the game.
local function clampWanted(n)
    n = math.floor(tonumber(n) or 0)
    if n < -1 then return -1 end
    if n > 6 then return 6 end
    return n
end

-- true or 1: as in the game; false or 0: off; nil or -1: follows the most stars.
local function switch(v)
    if v == true then return 1 end
    if v == false then return 0 end
    local n = math.floor(tonumber(v) or -1)
    if n > 0 then return 1 end
    if n == 0 then return 0 end
    return -1
end

-- exports['macca-world']:SetTime(hour, minute)
exports('SetTime', function(hour, minute)
    local dayMs = parseHour(('%s:%s'):format(hour, minute or 0))
    if not dayMs then return false end
    setDay(dayMs)
    send(-1)
    return true
end)

-- exports['macca-world']:GetTime(): hour, minute, second of the game.
exports('GetTime', function()
    local ms = nowMs()
    return ms // 3600000, (ms // 60000) % 60, (ms // 1000) % 60
end)

-- exports['macca-world']:SetTimeScale(ms): a minute of the game in real ms, 0 stops the clock.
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

-- exports['macca-world']:SetDensity(peds, vehicles, parked): in percent, 100 as in the game (population_*Density); without the third one,
-- the parked cars stay as they are.
exports('SetDensity', function(peds, vehicles, parked)
    setDensity(peds, vehicles, parked)
end)

-- exports['macca-world']:SetMaxWantedLevel(stars): 0, the police chase nobody; -1, as in the game.
exports('SetMaxWantedLevel', function(stars)
    world.wanted = clampWanted(stars)
    send(-1)
end)

-- exports['macca-world']:SetPolice(false): no police at all; true: the other settings count again.
exports('SetPolice', function(on)
    world.police = (on == false or tonumber(on) == 0) and 0 or 1
    send(-1)
end)

-- exports['macca-world']:SetPoliceReports(false): no police radio and no "crime reported"; nil, as the most stars.
exports('SetPoliceReports', function(on)
    world.reports = switch(on)
    send(-1)
end)

-- exports['macca-world']:SetPoliceDispatch(false): no backup sent to the players; nil, as the most stars.
exports('SetPoliceDispatch', function(on)
    world.dispatch = switch(on)
    send(-1)
end)

-- exports['macca-world']:SetRandomCops(false): no officer in the streets.
exports('SetRandomCops', function(on)
    world.cops = (on == false or tonumber(on) == 0) and 0 or 1
    send(-1)
end)

-- exports['macca-world']:GetPolice(): what the players apply (most stars, radio, backup, officers in the streets).
exports('GetPolice', function()
    return police()
end)

RegisterCommand('time', function(_, args)
    local dayMs = parseHour(args[1] or '')
    if not dayMs then
        print(T('time <hour> or time <hour:minute>'))
        return
    end
    setDay(dayMs)
    send(-1)
    print(T('time of the game: %s'):format(args[1]))
end, true)

RegisterCommand('timescale', function(_, args)
    local minuteMs = tonumber(args[1])
    if not minuteMs or minuteMs < 0 then
        print(T('timescale <real ms per game minute> (2000 like the game, 0 stops the time)'))
        return
    end
    setDay(nowMs())
    world.minuteMs = math.floor(minuteMs)
    send(-1)
    print(T('one game minute: %d ms'):format(world.minuteMs))
end, true)

RegisterCommand('weather', function(_, args)
    if not args[1] then
        print(T('weather <name> (%s…)'):format(table.concat(Config.Weathers, ', ')))
        return
    end
    world.weather = args[1]
    send(-1)
    print(T('weather: %s'):format(world.weather))
end, true)

RegisterCommand('population', function(_, args)
    if not args[1] then
        print(T('population <pedestrians %> [vehicles %] [parked %] (100: the population of the game, 0: none)'))
        return
    end
    local peds, vehicles, parked = setDensity(args[1], args[2], args[3])
    print(T('density: pedestrians %d%%, vehicles %d%%, parked %s (population_*Density)'):format(peds, vehicles,
        parked and parked .. ' %' or T('unchanged')))
end, true)

RegisterCommand('wanted', function(_, args)
    if not tonumber(args[1]) then
        print(T('wanted <most stars> (0: the police chase nobody, -1: like the game alone)'))
        return
    end
    world.wanted = clampWanted(args[1])
    send(-1)
    print(T('highest wanted level: %d'):format(world.wanted))
end, true)

RegisterCommand('police', function(_, args)
    if args[1] ~= '0' and args[1] ~= '1' then
        print(T('police <0|1> (0: no police at all; 1: after world_maxWantedLevel, world_policeReports, world_policeDispatch, world_randomCops)'))
        return
    end
    world.police = tonumber(args[1])
    send(-1)
    local p = police()
    print(T('police: most stars %d, radio %s, backup %s, officers in the streets %s'):format(p.wanted, tostring(p.reports), tostring(p.dispatch), tostring(p.cops)))
end, true)

-- A player who arrives, or whose resource restarts, gets the world at once.
AddEventHandler('playerJoining', function()
    send(source)
end)

RegisterNetEvent('macca-world:server:ask', function()
    send(source)
end)

CreateThread(function()
    world.minuteMs = Config.MinuteMs
    world.weather = Config.Weather
    -- An older setting (world_pedDensity, world_vehicleDensity): told once as population_*Density.
    if Config.PedDensity or Config.VehicleDensity then
        local peds, vehicles = setDensity(Config.PedDensity or 100, Config.VehicleDensity or Config.PedDensity or 100)
        print(T('world_pedDensity, world_vehicleDensity: now population_*Density (pedestrians %d%%, vehicles %d%%)'):format(peds, vehicles))
    end
    world.wanted = clampWanted(Config.MaxWantedLevel)
    world.reports, world.dispatch = switch(Config.PoliceReports), switch(Config.PoliceDispatch)
    world.cops = Config.RandomCops == 0 and 0 or 1
    world.police = Config.Police == 0 and 0 or 1
    local dayMs = parseHour(Config.Hour)
    if not dayMs then
        print(T('world_hour cannot be read ("%s"): noon'):format(Config.Hour))
        dayMs = 12 * 3600000
    end
    setDay(dayMs)
    local p = police()
    print(T('shared world: %s, one game minute every %d ms, %s, most stars %d, radio %s, backup %s, officers in the streets %s'):format(
        Config.Hour, world.minuteMs, world.weather, p.wanted, tostring(p.reports), tostring(p.dispatch), tostring(p.cops)))
    while true do
        Wait(Config.ResendMs)
        send(-1)
    end
end)
