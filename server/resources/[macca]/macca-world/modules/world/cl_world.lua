-- Authors : Macca
-- Date    : 2026-12-11
-- Desc    : the shared world on the side of the player: the clock of the game follows the one of the server (stopped between two
--           settings), the weather of the server replaces the cycle of the game, the police has its most stars, its radio, its backup
--           and its officers in the streets; the density of the population is set by the bridge (population_*Density)

local DAY_MS = 24 * 60 * 60 * 1000

-- The world received, the local time it came at (anchor), the weather already set.
local world = nil
local applied = nil

-- When the weather that was set must be in place (the end of its fade), and how many times it was put back since.
local settled, again = 0, 0

-- The most stars of the game, before ours.
local gameWanted = nil

local function nowMs()
    if world.minuteMs == 0 then return world.dayMs end
    return math.floor(world.dayMs + (GetGameTimer() - world.anchor) * 60000 / world.minuteMs) % DAY_MS
end

-- The game sometimes lets go of a frozen weather, just after the player arrives or when a script changes the time: it first plans the
-- same weather for what follows, then slides to its own within two minutes (seen on 31/12/2026). The same one is put back within a
-- second, before it can be seen, whether it is the one of the server or of a script; and the one of the server when a script gave its
-- own back (ClearWeatherTypePersist). A fade to another weather is left alone. Returns the hash of the one to put back; five times a
-- minute at most, for a name that this game does not know.
local function lostWeather()
    local since = GetGameTimer() - settled
    if since > 60000 then again = 0 end
    if not GetForcedWeather or since < 0 or again >= 5 then return nil end
    local forced, following = GetForcedWeather()
    forced, following = forced or 0, following or 0
    if forced ~= following then return nil end
    return forced ~= 0 and forced or GetHashKey(world.weather)
end

local function setWeather(hash, seconds)
    SetWeatherType(hash, true, true, seconds > 0, seconds, false, false)
    SetWeatherTypeFrozen(true)
    settled = GetGameTimer() + math.floor(seconds * 1000) + 500
end

local function applyClock()
    local ms = nowMs()
    PauseClock(true)
    SetClockTime(ms // 3600000, (ms // 60000) % 60, (ms // 1000) % 60, false)
    if applied ~= world.weather then
        -- At once the first time; then it fades.
        setWeather(GetHashKey(world.weather), applied and Config.WeatherFadeSeconds or 0.0)
        applied, again = world.weather, 0
        return
    end
    local lost = lostWeather()
    if lost then
        setWeather(lost, 0.0)
        again = again + 1
    end
end

-- A mission of the game can put its own back: ours is checked every second.
local function applyWanted()
    gameWanted = gameWanted or GetMaxWantedLevel()
    local wanted = world.wanted < 0 and gameWanted or world.wanted
    if GetMaxWantedLevel() ~= wanted then SetMaxWantedLevel(wanted) end
    if wanted == 0 then
        local ped = PlayerPedId()
        if GetPlayerWantedLevel(ped) > 0 then ClearPlayerWantedLevel(ped) end
    end
end

-- The police radio and "crime reported", the backup, the officers in the streets: false turns them off; true gives them back to
-- the game (once, when they were off); nil (an older server) changes nothing.
local cut = { dispatch = false, cops = false }

-- A client older than 0.0.8 does not have these natives: the police then only has its most stars, and the rest of the world goes on.
local cancelReports, enableDispatch, randomCops = CancelAllPoliceReports, EnableDispatchLaw2, SetCreateRandomCops
local function call(native, ...)
    if native then native(...) end
end

local function applyPolice()
    local ped = PlayerPedId()
    if world.dispatch == false then
        call(enableDispatch, ped, false)
        cut.dispatch = true
    elseif cut.dispatch then
        call(enableDispatch, ped, true)
        cut.dispatch = false
    end
    if world.cops == false then
        call(randomCops, false)
        cut.cops = true
    elseif cut.cops then
        call(randomCops, true)
        cut.cops = false
    end
end

RegisterNetEvent('macca-world:client:state', function(state)
    if not world then
        local ms = state.dayMs
        print(T('shared world received: %02d:%02d, %s'):format(ms // 3600000, (ms // 60000) % 60, state.weather))
    end
    world = {
        anchor = GetGameTimer(),
        dayMs = state.dayMs,
        minuteMs = state.minuteMs,
        weather = state.weather,
        wanted = state.wanted or -1,
        reports = state.reports,
        dispatch = state.dispatch,
        cops = state.cops,
    }
    applyClock()
    applyWanted()
    applyPolice()
end)

CreateThread(function()
    TriggerServerEvent('macca-world:server:ask')
    while true do
        Wait(1000)
        if world then
            applyClock()
            applyWanted()
            applyPolice()
        end
    end
end)

-- Without police: checked at every frame, so a star does not show even for a moment; a report that waits is cancelled before the
-- radio says it.
CreateThread(function()
    while true do
        if world and (world.wanted == 0 or world.reports == false) then
            if world.wanted == 0 then applyWanted() end
            if world.reports == false then call(cancelReports) end
            Wait(0)
        else
            Wait(1000)
        end
    end
end)

-- The resource stops: the game takes back its time, its weather and its police.
AddEventHandler('onClientResourceStop', function(resource)
    if resource ~= GetCurrentResourceName() then return end
    PauseClock(false)
    SetWeatherTypeFrozen(false)
    if gameWanted then SetMaxWantedLevel(gameWanted) end
    if cut.dispatch then call(enableDispatch, PlayerPedId(), true) end
    if cut.cops then call(randomCops, true) end
end)
