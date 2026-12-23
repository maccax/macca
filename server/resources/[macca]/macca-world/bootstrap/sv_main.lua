-- Authors : Macca
-- Date    : 2026-12-11
-- Desc    : start of the shared world, on the server: the convars replace the settings

-- An older setting, no longer in the template files: nil when it is not set, or at 100 ("as in the game": it changed nothing, and
-- would replace population_*Density).
local function legacy(name)
    local value = tonumber(GetConvar(name, ''))
    if not value or value >= 100 then return nil end
    return value
end

Config.Hour = GetConvar('world_hour', Config.Hour)
Config.MinuteMs = math.max(0, GetConvarInt('world_minuteMs', Config.MinuteMs))
Config.Weather = GetConvar('world_weather', Config.Weather)
Config.PedDensity = legacy('world_pedDensity')
Config.VehicleDensity = legacy('world_vehicleDensity')
Config.MaxWantedLevel = GetConvarInt('world_maxWantedLevel', Config.MaxWantedLevel)
Config.PoliceReports = GetConvarInt('world_policeReports', Config.PoliceReports)
Config.PoliceDispatch = GetConvarInt('world_policeDispatch', Config.PoliceDispatch)
Config.RandomCops = GetConvarInt('world_randomCops', Config.RandomCops)
Config.Police = GetConvarInt('world_police', Config.Police)
