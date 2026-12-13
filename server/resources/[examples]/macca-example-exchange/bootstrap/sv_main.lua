-- Authors : Macca
-- Date    : 2026-12-05
-- Desc    : démarrage de l'exemple d'échange, côté serveur

AddEventHandler('playerJoining', function()
    print(('%s arrive (joueur %d)'):format(GetPlayerName(source), source))
end)

AddEventHandler('playerDropped', function(reason)
    print(('%s est parti : %s'):format(GetPlayerName(source), reason))
end)
