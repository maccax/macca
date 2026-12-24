-- Authors : Macca
-- Date    : 2026-12-23
-- Desc    : the players of the server: go to one, bring them, heal, freeze, kick or ban them

-- The list comes from the server when the section opens; the rights (kick, ban) too.
local players, rights, asked_at = {}, {}, -10000

local REASONS = { T('Behavior'), T('Cheating'), T('Insults'), T('Advertising'), T('No reason given') }
local DURATIONS = {
    { label = '30 minutes', value = '30m' }, { label = T('12 hours'), value = '12h' }, { label = T('1 day'), value = '1d' },
    { label = T('7 days'), value = '7d' }, { label = T('For good'), value = 'perm' },
}
local reason, duration = 1, 1

RegisterNetEvent('macca-admin-menu:players', function(list, given)
    players, rights = list, given
    Refresh()
end)

local function ask()
    asked_at = GetGameTimer()
    TriggerServerEvent('macca-admin-menu:players:request')
end
local function act(what, id, value) TriggerServerEvent('macca-admin-menu:players:act', what, id, value) end

-- Flat: the distance you read on the map.
local function distance(p)
    if not p.x then return T('arriving') end
    local me = GetEntityCoords(PlayerPedId())
    local m = math.sqrt((p.x - me.x) ^ 2 + (p.y - me.y) ^ 2)
    return m < 1000 and ('%d m'):format(math.floor(m)) or ('%.1f km'):format(m / 1000)
end

local function options(list)
    local t = {}
    for i, v in ipairs(list) do t[i] = { label = v.label or v } end
    return t
end

Levels.players = function()
    -- The level is built again each time you do something: asking every two seconds is enough.
    if GetGameTimer() - asked_at > 2000 then ask() end
    local me, items = GetPlayerServerId(PlayerId()), {}
    for _, p in ipairs(players) do
        items[#items + 1] = {
            label = p.name,
            description = p.id == me and T('This is you.') or T('Join them, help them, kick them.'),
            trailing = p.id == me and T('no. %d'):format(p.id) or T('no. %d · %s'):format(p.id, distance(p)),
            keywords = tostring(p.id),
            submenu = 'one_player:' .. p.id,
        }
    end
    if #items == 0 then items[1] = { label = T('The list is coming'), disabled = true } end
    return { title = T('Players'), subtitle = T('%d on the server'):format(#players), items = items }
end

-- A command of the server, run by this player. Its answer is in the F8 console; the list, read again, tells whether they left.
local function command(line, message)
    ExecuteCommand(line)
    SetTimeout(500, ask)
    return message
end

local function sanctions(items, p)
    if not rights.kick and not rights.ban then return end
    items[#items + 1] = { type = 'separator', label = T('Sanctions') }
    items[#items + 1] = {
        type = 'list', label = T('Reason'), description = T('They read it when they leave.'), options = options(REASONS), value = reason,
        change = function(rank) reason = rank end,
    }
    if rights.kick then
        items[#items + 1] = {
            label = T('Kick'),
            description = T('They leave the server, and can come back.'),
            action = function() return command(('kick %d %s'):format(p.id, REASONS[reason]), T('%s is kicked.'):format(p.name)) end,
        }
    end
    if rights.ban then
        local length = DURATIONS[duration]
        items[#items + 1] = {
            type = 'list', label = T('Length of the ban'), options = options(DURATIONS), value = duration,
            change = function(rank) duration = rank end,
        }
        items[#items + 1] = {
            label = T('Ban'),
            description = T('They leave the server and cannot come back (%s). The "unban" command lifts the ban.'):format(length.label:lower()),
            action = function() return command(('ban %d %s %s'):format(p.id, length.value, REASONS[reason]), T('%s is banned (%s).'):format(p.name, length.label:lower())) end,
        }
    end
end

Levels.one_player = function(argument)
    local p
    for _, one in ipairs(players) do
        if one.id == tonumber(argument) then p = one end
    end
    if not p then return { title = T('Player gone'), items = { { label = T('This player is no longer here'), disabled = true } } } end
    local heal = {
        label = T('Heal them'),
        description = T('Their health is back to full. Down, they get up.'),
        action = function() act('heal', p.id) return T('%s is healed.'):format(p.name) end,
    }
    if p.id == GetPlayerServerId(PlayerId()) then
        return { title = p.name, subtitle = T('this is you'), items = { { label = T('Heal me'), description = T('Your health is back to full. Down, you get up.'), action = Heal } } }
    end
    local items = {
        {
            label = T('Go to them'),
            description = p.x and T('You arrive next to them, in the same instance.') or T('They are not in town yet.'),
            disabled = not p.x,
            action = function() act('join', p.id) return T('You join %s.'):format(p.name) end,
        },
        {
            label = T('Bring them to me'),
            description = p.x and T('They arrive next to you, with their car if they drive.') or T('They are not in town yet.'),
            disabled = not p.x,
            action = function() act('bring', p.id) return T('%s is coming.'):format(p.name) end,
        },
        heal,
        {
            type = 'checkbox',
            label = T('Freeze them'),
            description = T('They can no longer move, on foot or in a car.'),
            value = p.frozen,
            change = function(enabled) p.frozen = enabled == true act('freeze', p.id, p.frozen) end,
        },
    }
    sanctions(items, p)
    return { title = p.name, subtitle = T('player no. %d'):format(p.id), items = items }
end

-- What the server asks of this game, on behalf of an admin.
RegisterNetEvent('macca-admin-menu:healed', function() Heal() end)
RegisterNetEvent('macca-admin-menu:moved', function(x, y, z) TeleportTo(vector3(x + 2.0, y, z)) end)

local held = false
local function hold(enabled)
    held = enabled
    local ped = PlayerPedId()
    local vehicle = GetVehiclePedIsUsing(ped)
    if vehicle ~= 0 then FreezeEntityPosition(vehicle, enabled) end
    FreezeEntityPosition(ped, enabled)
    Keep('held', enabled and function(again) FreezeEntityPosition(again, true) end or nil)
end
RegisterNetEvent('macca-admin-menu:frozen', hold)

-- Stopped, the resource leaves nobody frozen.
AddEventHandler('onClientResourceStop', function(resource)
    if resource == GetCurrentResourceName() and held then hold(false) end
end)
