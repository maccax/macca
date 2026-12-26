-- Ce que le JavaScript d'une ressource demande à son Lua (`prelude.js` s'en sert). Les fonctions qui portent des valeurs du script d'une ressource à l'autre, ou d'un côté à
-- l'autre, passent par ici : un tableau de trois nombres y reste un tableau.
local J = {}
local pack, unpack = table.pack, table.unpack

for _, name in ipairs({
    'AddEventHandler', 'RegisterNetEvent', 'RemoveEventHandler', 'TriggerEvent', 'TriggerServerEvent', 'TriggerLatentServerEvent', 'TriggerClientEvent',
    'TriggerLatentClientEvent', 'TriggerClientEventNear', 'TriggerClientEventInChannel', 'SetStateBagValue', 'GetStateBagValue', 'AddStateBagChangeHandler', 'RegisterCommand', 'SetTimeout',
    'ClearTimeout', 'SendNuiMessage', 'PerformHttpRequest', 'print', 'GetPlayers', 'GetPlayerIdentifiers',
    -- Celles qui attendent dans leur fil : en JavaScript, elles rendent une promesse.
    'CreateVehicle', 'CreatePed', 'CreateObject', 'CreateObjectNoOffset', 'CreateWeaponObject', 'CreatePedPortrait', 'SetPlayerModel', 'PerformHttpRequestAwait',
}) do
    J[name] = rawget(_G, name)
end
J.server = IsDuplicityVersion()

function J.source() return source end

-- `f` dans un fil : `done(true, valeurs…)` ou `done(false, message)`, tout de suite ou plus tard.
function J.spawn(f, done, ...)
    local args = pack(...)
    Macca.CreateThreadNow(function() done(pcall(f, unpack(args, 1, args.n))) end)
end

-- `f` à chaque image, jusqu'à ce qu'elle rende vrai.
function J.tick(f)
    CreateThread(function()
        while not f() do Wait(0) end
    end)
end

-- Une fonction JavaScript qui répond par `done`, tout de suite ou plus tard : celui qui l'appelle de Lua attend dans son fil, et sa faute devient la sienne.
function J.awaited(f)
    return function(...)
        local p = promise.new()
        f(function(ok, ...)
            if ok then p:resolve(pack(...)) else p:reject((...)) end
        end, ...)
        -- Sa faute telle quelle : elle dit déjà où elle est, dans le fichier JavaScript.
        local ok, answer = pcall(Macca.Await, p)
        if not ok then error(answer, 0) end
        return unpack(answer, 1, answer.n)
    end
end

function J.export(name, f) exports(name, J.awaited(f)) end

function J.call_export(resource, name, ...) return exports[resource][name](nil, ...) end

-- Une fonction rangée dans une table de la couche : Macca, Database, Sqlite.
function J.member(where, name)
    local t = rawget(_G, where)
    return t and t[name]
end

local function holder(kind, id)
    if kind == 'global' then return GlobalState end
    if kind == 'local' then return LocalPlayer.state end
    return (kind == 'player' and Player or Entity)(id).state
end
function J.state_get(kind, id, key) return holder(kind, id)[key] end
function J.state_set(kind, id, key, value, replicated)
    local state = holder(kind, id)
    if replicated == nil then state[key] = value else state:set(key, value, replicated) end
end

return J
