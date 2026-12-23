-- Authors : Macca
-- Date    : 2026-12-23
-- Desc    : les joueurs du serveur, pour qui a le droit du menu : la liste, et ce qu'on fait à l'un d'eux

-- Ceux qu'un admin immobilise, par numéro de joueur.
local frozen = {}

-- La place d'un joueur ; nil tant qu'il arrive.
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
    -- Expulser et bannir passent par les commandes du serveur : lui seul juge ces droits, et son journal garde qui l'a fait.
    TriggerClientEvent('macca-admin-menu:players', player, list, (CommandRights(player, { 'kick', 'ban' })))
end

RegisterNetEvent('macca-admin-menu:players:request', function()
    if IsAllowed(source) then send(source) end
end)

-- `who` arrive près de `other`, dans la même instance.
local function move(who, other)
    local at = place(other)
    if not at then return end
    SetPlayerRoutingBucket(who, GetPlayerRoutingBucket(other))
    TriggerClientEvent('macca-admin-menu:moved', who, at.x, at.y, at.z)
end

-- Ce qui se fait dans le jeu d'un joueur : l'ordre lui vient du serveur, jamais d'un autre joueur. Chacune rend le mot du journal.
local ACTIONS = {
    join = function(admin, target) move(admin, target) return 'rejoint' end,
    bring = function(admin, target) move(target, admin) return 'fait venir' end,
    heal = function(_, target) TriggerClientEvent('macca-admin-menu:healed', target) return 'soigne' end,
    freeze = function(_, target, on)
        frozen[target] = on == true or nil
        TriggerClientEvent('macca-admin-menu:frozen', target, on == true)
        return on == true and 'immobilise' or 'libère'
    end,
}

RegisterNetEvent('macca-admin-menu:players:act', function(what, target, value)
    local admin, action = source, ACTIONS[what]
    target = tonumber(target)
    if not IsAllowed(admin) or not action or not target or not DoesPlayerExist(target) then return end
    print(('%s (joueur %d) %s %s (joueur %d)'):format(GetPlayerName(admin), admin, action(admin, target, value), GetPlayerName(target), target))
    send(admin)
end)

AddEventHandler('playerDropped', function() frozen[tonumber(source)] = nil end)
