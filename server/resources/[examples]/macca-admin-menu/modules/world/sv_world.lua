-- Authors : Macca
-- Date    : 2026-12-06
-- Desc    : la population de la partie : le menu change les réglages du serveur (setr), que l'hôte pose dans le jeu

-- Ces réglages valent pour tout le serveur : seul un joueur qui a le droit du menu les change (IsAllowed,
-- bootstrap\sv_main.lua).
local SETTINGS = {
    population_vehicleDensity = true,
    population_parkedVehicleDensity = true,
    population_pedDensity = true,
}

-- Une valeur de 0 à 1 ; la convar répliquée arrive aux joueurs, et l'hôte la pose dans le jeu deux fois par seconde.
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
