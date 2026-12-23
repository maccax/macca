-- Authors : Macca
-- Date    : 2026-12-05
-- Desc    : receiving the message of a player, checking it, giving it to everyone

RegisterNetEvent('macca-example-exchange:server:say', function(text)
    -- 'source' is only good right now: keep it before any Wait.
    local player = source
    if type(text) ~= 'string' or #text == 0 or #text > Config.MaxLength then
        print(('message of player %d refused'):format(player))
        return
    end
    TriggerClientEvent('macca-example-exchange:client:message', -1, GetPlayerName(player), text, os.date('%H:%M:%S'))
end)
