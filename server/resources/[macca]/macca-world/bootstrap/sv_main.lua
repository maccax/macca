-- Authors : Macca
-- Date    : 2026-12-11
-- Desc    : démarrage du monde commun, côté serveur : les convars remplacent les réglages

-- Un réglage d'avant, absent des modèles : nil s'il n'est pas posé, ou à 100 (« comme le jeu » : il ne changeait rien, et
-- écraserait population_*Density).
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
