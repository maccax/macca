-- Authors : Macca
-- Date    : 2026-12-23
-- Desc    : the players of the server, for those who have the right of the menu: the list, and what is done to one of them

-- Those an admin froze, by the number of the player.
local frozen = {}

-- Where a player is; nil while they are joining.
local function place(player)
    local ped = GetPlayerPed(player)
    return ped ~= 0 and GetEntityCoords(ped) or nil
end

local function send(player)
    local list = {}
    for _, id in ipairs(GetPlayers()) do
        id = tonumber(id)
        local at = place(id)
        list[#list + 1] = { id = id, name = GetPlayerName(id) or '?', x = at and at.x, y = at and at.y, frozen = frozen[id] == true }
    end
    -- Kicking and banning go through the commands of the server: it alone judges these rights, and its log keeps who did it.
    TriggerClientEvent('macca-admin-menu:players', player, list, (CommandRights(player, { 'kick', 'ban' })))
end

RegisterNetEvent('macca-admin-menu:players:request', function()
    if IsAllowed(source) then send(source) end
end)

-- `who` arrives near `other`, in the same instance.
local function move(who, other)
    local at = place(other)
    if not at then return end
    SetPlayerRoutingBucket(who, GetPlayerRoutingBucket(other))
    TriggerClientEvent('macca-admin-menu:moved', who, at.x, at.y, at.z)
end

-- What happens in the game of a player: the order comes from the server, never from another player. Each one returns the word for the log.
local ACTIONS = {
    join = function(admin, target) move(admin, target) return T('joins') end,
    bring = function(admin, target) move(target, admin) return T('brings') end,
    heal = function(_, target) TriggerClientEvent('macca-admin-menu:healed', target) return T('heals') end,
    freeze = function(_, target, on)
        frozen[target] = on == true or nil
        TriggerClientEvent('macca-admin-menu:frozen', target, on == true)
        return on == true and T('freezes') or T('releases')
    end,
}

RegisterNetEvent('macca-admin-menu:players:act', function(what, target, value)
    local admin, action = source, ACTIONS[what]
    target = tonumber(target)
    if not IsAllowed(admin) or not action or not target or not DoesPlayerExist(target) then return end
    print(T('%s (player %d) %s %s (player %d)'):format(GetPlayerName(admin), admin, action(admin, target, value), GetPlayerName(target), target))
    send(admin)
end)

AddEventHandler('playerDropped', function() frozen[tonumber(source)] = nil end)
