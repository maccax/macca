-- Authors : Macca
-- Date    : 2026-12-05
-- Desc    : start of the exchange example, on the server

AddEventHandler('playerJoining', function()
    print(('%s joins (player %d)'):format(GetPlayerName(source), source))
end)

AddEventHandler('playerDropped', function(reason)
    print(('%s left: %s'):format(GetPlayerName(source), reason))
end)
