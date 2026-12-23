-- Authors : Macca
-- Date    : 2026-12-23
-- Desc    : les joueurs du serveur : aller à l'un, l'amener à soi, le soigner, l'immobiliser, l'expulser, le bannir

-- La liste vient du serveur, à l'ouverture de la section ; les droits (kick, ban) aussi.
local players, rights, asked_at = {}, {}, -10000

local REASONS = { 'Comportement', 'Triche', 'Insultes', 'Publicité', 'Sans raison donnée' }
local DURATIONS = {
    { label = '30 minutes', value = '30m' }, { label = '12 heures', value = '12h' }, { label = '1 jour', value = '1d' },
    { label = '7 jours', value = '7d' }, { label = 'Définitif', value = 'perm' },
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

-- À plat : la distance qu'on lit sur la carte.
local function distance(p)
    if not p.x then return 'arrive' end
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
    -- Le niveau se reconstruit à chaque geste : une demande toutes les deux secondes suffit.
    if GetGameTimer() - asked_at > 2000 then ask() end
    local me, items = GetPlayerServerId(PlayerId()), {}
    for _, p in ipairs(players) do
        items[#items + 1] = {
            label = p.name,
            description = p.id == me and 'C’est vous.' or 'Le rejoindre, l’aider, l’expulser.',
            trailing = p.id == me and ('n° %d'):format(p.id) or ('n° %d · %s'):format(p.id, distance(p)),
            keywords = tostring(p.id),
            submenu = 'one_player:' .. p.id,
        }
    end
    if #items == 0 then items[1] = { label = 'La liste arrive', disabled = true } end
    return { title = 'Joueurs', subtitle = ('%d sur le serveur'):format(#players), items = items }
end

-- Une commande du serveur, lancée par ce joueur-ci. Sa réponse est dans la console F8 ; la liste relue dit s'il est parti.
local function command(line, message)
    ExecuteCommand(line)
    SetTimeout(500, ask)
    return message
end

local function sanctions(items, p)
    if not rights.kick and not rights.ban then return end
    items[#items + 1] = { type = 'separator', label = 'Sanctions' }
    items[#items + 1] = {
        type = 'list', label = 'Raison', description = 'Il la lit en partant.', options = options(REASONS), value = reason,
        change = function(rank) reason = rank end,
    }
    if rights.kick then
        items[#items + 1] = {
            label = 'L’expulser',
            description = 'Il quitte le serveur, et peut revenir.',
            action = function() return command(('kick %d %s'):format(p.id, REASONS[reason]), ('%s est expulsé.'):format(p.name)) end,
        }
    end
    if rights.ban then
        local length = DURATIONS[duration]
        items[#items + 1] = {
            type = 'list', label = 'Durée du bannissement', options = options(DURATIONS), value = duration,
            change = function(rank) duration = rank end,
        }
        items[#items + 1] = {
            label = 'Le bannir',
            description = ('Il quitte le serveur et ne peut plus revenir (%s). La commande « unban » lève le bannissement.'):format(length.label:lower()),
            action = function() return command(('ban %d %s %s'):format(p.id, length.value, REASONS[reason]), ('%s est banni (%s).'):format(p.name, length.label:lower())) end,
        }
    end
end

Levels.one_player = function(argument)
    local p
    for _, one in ipairs(players) do
        if one.id == tonumber(argument) then p = one end
    end
    if not p then return { title = 'Joueur parti', items = { { label = 'Ce joueur n’est plus là', disabled = true } } } end
    local heal = {
        label = 'Le soigner',
        description = 'Sa santé revient au maximum. À terre, il se relève.',
        action = function() act('heal', p.id) return ('%s est soigné.'):format(p.name) end,
    }
    if p.id == GetPlayerServerId(PlayerId()) then
        return { title = p.name, subtitle = 'c’est vous', items = { { label = 'Me soigner', description = 'Votre santé revient au maximum. À terre, vous vous relevez.', action = Heal } } }
    end
    local items = {
        {
            label = 'Aller à lui',
            description = p.x and 'Vous arrivez à côté de lui, dans la même instance.' or 'Il n’est pas encore en ville.',
            disabled = not p.x,
            action = function() act('join', p.id) return ('Vous rejoignez %s.'):format(p.name) end,
        },
        {
            label = 'L’amener à moi',
            description = p.x and 'Il arrive à côté de vous, avec sa voiture s’il conduit.' or 'Il n’est pas encore en ville.',
            disabled = not p.x,
            action = function() act('bring', p.id) return ('%s arrive.'):format(p.name) end,
        },
        heal,
        {
            type = 'checkbox',
            label = 'L’immobiliser',
            description = 'Il ne peut plus bouger, à pied comme en voiture.',
            value = p.frozen,
            change = function(enabled) p.frozen = enabled == true act('freeze', p.id, p.frozen) end,
        },
    }
    sanctions(items, p)
    return { title = p.name, subtitle = ('joueur n° %d'):format(p.id), items = items }
end

-- Ce que le serveur demande à ce jeu-ci, au nom d'un admin.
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

-- La ressource arrêtée ne laisse personne immobile.
AddEventHandler('onClientResourceStop', function(resource)
    if resource == GetCurrentResourceName() and held then hold(false) end
end)
