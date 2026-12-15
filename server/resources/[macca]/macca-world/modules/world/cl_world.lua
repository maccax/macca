-- Authors : Macca
-- Date    : 2026-12-11
-- Desc    : le monde commun chez le joueur : l'horloge du jeu suit celle du serveur (arrêtée entre deux mises à
--           l'heure), la météo du serveur remplace le cycle du jeu, la densité est redite à chaque image, la police a son plafond,
--           sa radio, ses renforts et ses policiers des rues

local DAY_MS = 24 * 60 * 60 * 1000

-- Le monde reçu, l'heure locale de sa réception (anchor), la météo déjà posée, la boucle de densité en marche.
local world = nil
local applied = nil
local holding = false

-- Le plafond d'étoiles du jeu, avant le nôtre.
local gameWanted = nil

local function nowMs()
    if world.minuteMs == 0 then return world.dayMs end
    return math.floor(world.dayMs + (GetGameTimer() - world.anchor) * 60000 / world.minuteMs) % DAY_MS
end

local function applyClock()
    local ms = nowMs()
    PauseClock(true)
    SetClockTime(ms // 3600000, (ms // 60000) % 60, (ms // 1000) % 60, false)
    if applied ~= world.weather then
        -- La première fois d'un coup ; ensuite en fondu.
        local fade = applied ~= nil
        SetWeatherTypeNow(GetHashKey(world.weather), true, true, fade, fade and Config.WeatherFadeSeconds or 0.0, false, false)
        SetWeatherTypeFrozen(true)
        applied = world.weather
    end
end

-- Les natives de densité ne valent que pour l'image : redites à chaque image tant qu'elle est sous 100 %.
local function holdDensity()
    if holding or not (world.peds < 100 or world.vehicles < 100) then return end
    holding = true
    CreateThread(function()
        while world and (world.peds < 100 or world.vehicles < 100) do
            local peds, vehicles = world.peds / 100.0, world.vehicles / 100.0
            SetPedDensityMultiplierThisFrame(peds)
            SetVehicleDensityMultiplierThisFrame(vehicles)
            SetRandomVehicleDensityMultiplierThisFrame(vehicles)
            SetParkedVehicleDensityMultiplierThisFrame(vehicles)
            Wait(0)
        end
        holding = false
    end)
end

-- Une mission du jeu peut remettre son plafond : le nôtre est revérifié à chaque seconde.
local function applyWanted()
    gameWanted = gameWanted or GetMaxWantedLevel()
    local wanted = world.wanted < 0 and gameWanted or world.wanted
    if GetMaxWantedLevel() ~= wanted then SetMaxWantedLevel(wanted) end
    if wanted == 0 then
        local ped = PlayerPedId()
        if GetPlayerWantedLevel(ped) > 0 then ClearPlayerWantedLevel(ped) end
    end
end

-- La radio de la police et « Crime signalé », les renforts, les policiers des rues : false les coupe ; true les rend au jeu
-- (une fois, s'ils étaient coupés) ; nil (un serveur d'avant) ne touche à rien.
local cut = { dispatch = false, cops = false }

-- Un client d'avant 0.0.8 n'a pas ces natives : la police s'en tient alors au plafond, le reste du monde continue.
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
        print(('monde commun reçu : %02d:%02d, %s, passants %d %%, véhicules %d %%'):format(
            ms // 3600000, (ms // 60000) % 60, state.weather, state.peds, state.vehicles))
    end
    world = {
        anchor = GetGameTimer(),
        dayMs = state.dayMs,
        minuteMs = state.minuteMs,
        weather = state.weather,
        peds = state.peds,
        vehicles = state.vehicles,
        wanted = state.wanted or -1,
        reports = state.reports,
        dispatch = state.dispatch,
        cops = state.cops,
    }
    applyClock()
    applyWanted()
    applyPolice()
    holdDensity()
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

-- Sans police : revérifié à chaque image, une étoile ne s'affiche pas même un instant ; un signalement en attente est annulé
-- avant que la radio ne le dise.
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

-- La ressource arrêtée : le jeu reprend son heure, sa météo et sa police.
AddEventHandler('onClientResourceStop', function(resource)
    if resource ~= GetCurrentResourceName() then return end
    PauseClock(false)
    SetWeatherTypeFrozen(false)
    if gameWanted then SetMaxWantedLevel(gameWanted) end
    if cut.dispatch then call(enableDispatch, PlayerPedId(), true) end
    if cut.cops then call(randomCops, true) end
end)
