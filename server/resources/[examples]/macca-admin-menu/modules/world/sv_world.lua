-- Authors : Macca
-- Date    : 2026-12-06
-- Desc    : the world of the whole server: the population, the time, the weather and the police, for those who have the right of the menu

-- These settings count for the whole server: only a player with the right of the menu changes them (IsAllowed,
-- bootstrap/sv_main.lua).
local SETTINGS = {
    population_vehicleDensity = true,
    population_parkedVehicleDensity = true,
    population_pedDensity = true,
}

-- A value from 0 to 1; the replicated convar reaches the players, and Macca reads it again every second.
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

-- The time, the weather and the police belong to macca-world, which tells every player. Each request is checked here: what comes from a player is not trusted.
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
        return print(T('the world cannot be set: macca-world is not started'))
    end
    WORLD[what](exports['macca-world'], value)
end)
