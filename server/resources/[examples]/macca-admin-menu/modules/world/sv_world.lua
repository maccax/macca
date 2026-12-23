-- Authors : Macca
-- Date    : 2026-12-06
-- Desc    : le monde de tout le serveur : la population, l'heure, la météo et la police, pour qui a le droit du menu

-- Ces réglages valent pour tout le serveur : seul un joueur qui a le droit du menu les change (IsAllowed,
-- bootstrap\sv_main.lua).
local SETTINGS = {
    population_vehicleDensity = true,
    population_parkedVehicleDensity = true,
    population_pedDensity = true,
}

-- Une valeur de 0 à 1 ; la convar répliquée arrive aux joueurs, et leur pont la relit toutes les secondes.
RegisterNetEvent('macca-admin-menu:population', function(convar, value)
    if not IsAllowed(source) then
        return
    end
    value = tonumber(value)
    if not SETTINGS[convar] or not value or value < 0 or value > 1 then
        return
    end
    SetConvarReplicated(convar, ('%.2f'):format(value))
end)

-- L'heure, la météo et la police sont à macca-world, qui les redit à chaque joueur. Chaque demande est vérifiée ici : ce qui vient d'un joueur ne se croit pas.
local WORLD = {
    hour = function(world, value)
        value = tonumber(value)
        if value and value >= 0 and value < 24 then world:SetTime(math.floor(value), 0) end
    end,
    weather = function(world, value)
        if type(value) == 'string' and #value <= 40 and value:match('^[%w_]+$') then world:SetWeather(value) end
    end,
    cops = function(world, value) world:SetRandomCops(value == true) end,
    stars = function(world, value)
        value = tonumber(value)
        if value and value >= 0 and value <= 6 then world:SetMaxWantedLevel(math.floor(value)) end
    end,
}

RegisterNetEvent('macca-admin-menu:world', function(what, value)
    if not IsAllowed(source) or not WORLD[what] then return end
    if GetResourceState('macca-world') ~= 'started' then
        return print('le monde ne se règle pas : macca-world n’est pas démarrée')
    end
    WORLD[what](exports['macca-world'], value)
end)
