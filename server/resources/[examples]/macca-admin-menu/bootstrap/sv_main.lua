-- Authors : Macca
-- Date    : 2026-12-09
-- Desc    : le droit du menu admin : le serveur seul décide qui l'ouvre et qui s'en sert

-- Ce joueur a-t-il le droit du menu (Config.right, la liste de droits du serveur : permissions.cfg) ?
function IsAllowed(player)
    return player ~= nil and player ~= '' and IsPlayerAceAllowed(player, Config.right) == true
end

-- F6 : le joueur demande à ouvrir le menu ; le serveur répond oui ou non, à chaque fois (un droit retiré en cours de
-- partie vaut dès l'ouverture suivante).
RegisterNetEvent('macca-admin-menu:open', function()
    local player = source
    local allowed = IsAllowed(player)
    if not allowed then
        print(('le joueur %s (%s) demande le menu admin : refusé, sans le droit %s'):format(
            player, GetPlayerName(player) or '?', Config.right))
    end
    TriggerClientEvent('macca-admin-menu:open', player, allowed)
end)
