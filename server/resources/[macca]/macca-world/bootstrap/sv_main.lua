-- Authors : Macca
-- Date    : 2026-12-11
-- Desc    : démarrage du monde commun, côté serveur : les convars remplacent les réglages

local function percent(name, default)
    local value = GetConvarInt(name, default)
    if value < 0 then return 0 end
    if value > 100 then return 100 end
    return value
end

Config.Hour = GetConvar('world_hour', Config.Hour)
Config.MinuteMs = math.max(0, GetConvarInt('world_minuteMs', Config.MinuteMs))
Config.Weather = GetConvar('world_weather', Config.Weather)
Config.PedDensity = percent('world_pedDensity', Config.PedDensity)
Config.VehicleDensity = percent('world_vehicleDensity', Config.VehicleDensity)
Config.MaxWantedLevel = GetConvarInt('world_maxWantedLevel', Config.MaxWantedLevel)
Config.PoliceReports = GetConvarInt('world_policeReports', Config.PoliceReports)
Config.PoliceDispatch = GetConvarInt('world_policeDispatch', Config.PoliceDispatch)
Config.RandomCops = GetConvarInt('world_randomCops', Config.RandomCops)
Config.Police = GetConvarInt('world_police', Config.Police)
