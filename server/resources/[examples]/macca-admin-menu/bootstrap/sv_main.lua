-- Authors : Macca
-- Date    : 2026-12-09
-- Desc    : the right of the admin menu: only the server decides who opens it and who uses it

-- Does this player have the right of the menu (Config.right, in the rights of the server: permissions.cfg)?
function IsAllowed(player)
    return player ~= nil and player ~= '' and IsPlayerAceAllowed(player, Config.right) == true
end

-- The commands of the server this player may run, among `names`. The menu shows only those; the server judges again when it gets them.
function CommandRights(player, names)
    local rights, any = {}, false
    for _, name in ipairs(names) do
        rights[name] = IsPlayerAceAllowed(player, 'command.' .. name) == true
        any = any or rights[name]
    end
    return rights, any
end

-- F6: the player asks to open the menu; the server says yes or no, each time (a right taken away during
-- the game counts from the next opening).
RegisterNetEvent('macca-admin-menu:open', function()
    local player = source
    local allowed = IsAllowed(player)
    if not allowed then
        print(T('player %s (%s) asks for the admin menu: refused, without the right %s'):format(
            player, GetPlayerName(player) or '?', Config.right))
    end
    local _, resources = CommandRights(player, { 'start', 'stop', 'restart' })
    TriggerClientEvent('macca-admin-menu:open', player, allowed, { resources = resources })
end)
