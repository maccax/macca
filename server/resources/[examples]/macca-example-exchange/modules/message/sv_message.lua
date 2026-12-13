-- Authors : Macca
-- Date    : 2026-12-05
-- Desc    : recevoir le message d'un joueur, le vérifier, le rendre à tous

RegisterNetEvent('macca-example-exchange:server:say', function(text)
    -- « source » ne vaut que tout de suite : on le garde avant tout Wait.
    local player = source
    if type(text) ~= 'string' or #text == 0 or #text > Config.MaxLength then
        print(('message refusé du joueur %d'):format(player))
        return
    end
    TriggerClientEvent('macca-example-exchange:client:message', -1, GetPlayerName(player), text, os.date('%H:%M:%S'))
end)
