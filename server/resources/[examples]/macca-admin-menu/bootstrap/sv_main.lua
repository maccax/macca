-- Authors : Macca
-- Date    : 2026-12-09
-- Desc    : le droit du menu admin : le serveur seul décide qui l'ouvre et qui s'en sert

-- Ce joueur a-t-il le droit du menu (Config.right, la liste de droits du serveur : permissions.cfg) ?
function IsAllowed(player)
    return player ~= nil and player ~= '' and IsPlayerAceAllowed(player, Config.right) == true
end

-- Les commandes du serveur que ce joueur peut lancer, parmi `names`. Le menu ne montre que celles-là ; le serveur juge encore quand il les reçoit.
function CommandRights(player, names)
    local rights, any = {}, false
    for _, name in ipairs(names) do
        rights[name] = IsPlayerAceAllowed(player, 'command.' .. name) == true
        any = any or rights[name]
    end
    return rights, any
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
    local _, resources = CommandRights(player, { 'start', 'stop', 'restart' })
    TriggerClientEvent('macca-admin-menu:open', player, allowed, { resources = resources })
end)
