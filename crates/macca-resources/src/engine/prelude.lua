-- Le prélude des ressources.
-- Posé dans l'état Lua de chaque ressource avant ses scripts : les mots des ressources, écrits en Lua au-dessus des
-- primitives du moteur (la table M, que les scripts ne voient pas). Une primitive « à compte rendu » rend
-- (true, valeurs…) ou (false, message) : `report` en fait une erreur Lua ordinaire, un texte qui porte le
-- fichier et la ligne du script appelant.
local M = ...

local type, error, select, tostring, tonumber = type, error, select, tostring, tonumber
local rawget, rawset, rawlen, setmetatable, getmetatable = rawget, rawset, rawlen, setmetatable, getmetatable
local pairs, pcall = pairs, pcall
local co_yield, co_isyieldable = coroutine.yield, coroutine.isyieldable
local t_concat = table.concat
local s_sub, s_format = string.sub, string.format
local m_sqrt = math.sqrt

local IS_SERVER = M.server
-- La marque d'un fil qui attend un résultat venu d'ailleurs (un export qui attend, une promesse).
local WAITING = M.waiting

-- ---------------------------------------------------------------------------------------------------------------
-- Le bac à sable : ni fichiers, ni système, ni code compilé.

-- (Luau : ni `loadstring`, ni `getfenv`/`setfenv`, qui changeraient l'environnement d'une fonction et feraient perdre à toute la ressource les appels rapides
-- des bibliothèques ; `require` est le nôtre, plus bas.)
dofile, loadfile, require, loadstring, getfenv, setfenv = nil, nil, nil, nil, nil, nil
do
    -- `load` de Lua 5.4 : du texte seulement, compilé par l'hôte, avec un environnement si on le donne.
    local load_chunk = M.load
    function load(chunk, name, _mode, ...)
        if select('#', ...) == 0 then return load_chunk(chunk, name) end
        return load_chunk(chunk, name, (...))
    end
end
os = { time = os.time, clock = os.clock, date = os.date, difftime = os.difftime }
-- Le nettoyage de la mémoire est l'affaire de la couche (un budget par image) : un script ne peut que compter.
do
    local count = collectgarbage
    function collectgarbage(what)
        if what == 'count' then return count('count') end
        error("collectgarbage: only 'count' is allowed. The runtime handles garbage collection", 2)
    end
end

-- Luau n'a qu'un genre de nombre (un réel de 64 bits, exact jusqu'à 2^53 pour les entiers) : `math.type` dit
-- « integer » pour un nombre entier ainsi représenté, « float » pour les autres, comme le ferait le
-- JavaScript. `7.0` et `7` sont le même nombre.
do
    local floor = math.floor
    math.type = function(x)
        if type(x) ~= 'number' then return nil end
        if x == floor(x) and x >= -9007199254740992 and x <= 9007199254740992 then return 'integer' end
        return 'float'
    end
end

-- Toujours appelée en retour final (`return compte_rendu(M.x(...))`). Luau ne remplace pas le cadre d'un appel
-- final : le niveau 3 désigne le script qui a appelé la fonction publique.
local function report(ok, ...)
    if ok then return ... end
    error((...), 3)
end

local function callable(f, what)
    local t = type(f)
    if t == 'function' then return f end
    if t == 'table' then
        local mt = getmetatable(f)
        if type(mt) == 'table' and mt.__call then return function(...) return f(...) end end
    end
    error(what .. ': a function is expected, got ' .. t, 3)
end

local function expect_text(v, what)
    if type(v) ~= 'string' then error(what .. ': a string is expected, got ' .. type(v), 3) end
    return v
end

for name, primitive in pairs(M.public) do
    _G[name] = function(...) return report(primitive(...)) end
end
for name, func in pairs(M.direct) do
    _G[name] = func
end

-- ---------------------------------------------------------------------------------------------------------------
-- Écrire.

local write = M.write

function print(...)
    local n = select('#', ...)
    if n == 1 then return write(tostring((...))) end
    local t = {}
    for i = 1, n do t[i] = tostring((select(i, ...))) end
    write(t_concat(t, '\t'))
end

-- ---------------------------------------------------------------------------------------------------------------
-- Les fils.

function Wait(ms)
    if not co_isyieldable() then
        error("Wait called outside a thread: top-level code cannot wait. Use CreateThread", 2)
    end
    if ms ~= nil and type(ms) ~= 'number' then
        error('Wait: a duration in milliseconds is expected, got ' .. type(ms), 2)
    end
    co_yield(ms)
end

function CreateThread(f)
    return M.create_thread(callable(f, 'CreateThread'))
end

function SetTimeout(ms, f)
    if type(ms) ~= 'number' then error('SetTimeout: a duration in milliseconds is expected, got ' .. type(ms), 2) end
    return M.timer(ms, callable(f, 'SetTimeout'))
end

function ClearTimeout(number)
    return M.cancel_thread(number)
end

-- La table Macca ; Citizen, l'ancien nom, est la même table.
Macca = {
    CreateThread = CreateThread,
    Wait = Wait,
    SetTimeout = SetTimeout,
    ClearTimeout = ClearTimeout,
    CreateThreadNow = function(f) return M.create_thread_now(callable(f, 'Macca.CreateThreadNow')) end,
    Trace = function(text) write(tostring(text)) end,
}
Citizen = Macca

-- ---------------------------------------------------------------------------------------------------------------
-- Les événements.

-- playerConnecting reçoit (nom, setKickReason, deferrals) : refuser ou faire patienter celui qui arrive.
local function connecting(f)
    return function(player_name, ...)
        local id, ticket, released = source, nil, false
        local function words(text) return text ~= nil and tostring(text) or nil end
        local ok, fault = pcall(f, player_name, function(reason) report(M.connecting('reason', id, nil, words(reason))) end, {
            defer = function() ticket = ticket or report(M.connecting('hold', id)) end,
            update = function(text) report(M.connecting('update', id, nil, words(text))) end,
            done = function(reason)
                -- La raison d'abord : si elle ne se lit pas, rien n'est rendu, et la faute compte.
                local said = words(reason)
                report(M.connecting('done', id, ticket, said))
                released = true
            end,
            presentCard = function() error('deferrals.presentCard: cards are not available, use deferrals.update', 2) end,
            handover = function() end,
        }, ...)
        if ok then return end
        -- En faute pendant qu'elle le retient, elle ne le laisserait jamais entrer. Refusé, et pas admis : une liste d'invités en panne n'ouvre pas la porte à tous. Après son `done`, elle a déjà dit oui.
        if ticket and not released then M.connecting('done', id, ticket, ('the resource %s of this server has an error, its console says which'):format(GetCurrentResourceName())) end
        error(fault, 0)
    end
end

function AddEventHandler(name, f)
    expect_text(name, "AddEventHandler (event name)")
    f = callable(f, 'AddEventHandler')
    if name == 'playerConnecting' then f = connecting(f) end
    return { key = M.add_handler(name, f), name = name }
end

function RemoveEventHandler(data)
    if type(data) ~= 'table' or type(data.name) ~= 'string' or not data.key then
        error('RemoveEventHandler: expected the handle returned by AddEventHandler', 2)
    end
    M.remove_handler(data.name, data.key)
end

function RegisterNetEvent(name, f)
    expect_text(name, "RegisterNetEvent (event name)")
    M.register_net(name)
    if f ~= nil then
        return { key = M.add_handler(name, callable(f, 'RegisterNetEvent')), name = name }
    end
end

function TriggerEvent(name, ...)
    return report(M.trigger(name, ...))
end

function CancelEvent() M.cancel_event() end
function WasEventCanceled() return M.event_canceled() end

if IS_SERVER then
    RegisterServerEvent = RegisterNetEvent
    function TriggerClientEventNear(name, instance, x, y, z, radius, ...)
        return report(M.to_nearby(name, instance, x, y, z, radius, ...))
    end
    function TriggerClientEventInChannel(name, instance, channel, ...)
        return report(M.to_channel(name, instance, channel, ...))
    end
    function JoinPlayerChannel(player, channel)
        return report(M.join_channel(player, channel))
    end
    function LeavePlayerChannel(player, channel)
        return report(M.leave_channel(player, channel))
    end
    function TriggerClientEvent(name, target, ...)
        return report(M.to_client(name, target, ...))
    end
    -- Une grosse charge part par morceaux, à `rate` octets par seconde ; son événement se déclenche quand tout est arrivé.
    function TriggerLatentClientEvent(name, target, rate, ...)
        return report(M.to_client_slowly(name, target, rate, ...))
    end
else
    function TriggerServerEvent(name, ...)
        return report(M.to_server(name, ...))
    end
    function TriggerLatentServerEvent(name, rate, ...)
        return report(M.to_server_slowly(name, rate, ...))
    end
end

-- ---------------------------------------------------------------------------------------------------------------
-- Les commandes.

function RegisterCommand(name, f, restricted)
    expect_text(name, 'RegisterCommand (command name)')
    return report(M.command(name, callable(f, 'RegisterCommand'), restricted and true or false))
end

function ExecuteCommand(text)
    return report(M.execute(expect_text(text, 'ExecuteCommand')))
end

-- ---------------------------------------------------------------------------------------------------------------
-- Un script en plusieurs fichiers : `require 'modules.money'` exécute `modules/money.lua` une seule fois et rend ce qu'il rend ; `'@other/modules.money'`, le fichier
-- d'une autre ressource, exécuté ici : chaque ressource a ses propres modules. Côté client, le manifeste le donne (`files { }`).
do
    local modules, read, compile = {}, LoadResourceFile, load
    function require(name)
        local from, path = expect_text(name, 'require'):match('^@([^/]+)/(.+)$')
        from, path = from or GetCurrentResourceName(), path or name
        if not path:lower():find('%.lua$') then path = path:gsub('%.', '/') .. '.lua' end
        local key, me = (from .. '/' .. path):lower(), coroutine.running() or 'main'
        -- Un autre fil le charge et attend quelque chose : son résultat vaut pour tous. Le même fil : il se demande lui-même.
        while modules[key] and modules[key].thread do
            if modules[key].thread == me then error(("require: '%s' asks for itself, directly or through another file"):format(name), 2) end
            Wait(0)
        end
        if modules[key] then return modules[key].value end
        local text = read(from, path)
        if not text then
            error(("require: no file '%s' in '%s'%s"):format(path, from, IsDuplicityVersion() and '' or ' (on the client, list it in files { })'), 2)
        end
        local chunk, why = compile(text, ('@%s/%s'):format(from, path))
        if not chunk then error(why, 0) end
        modules[key] = { thread = me }
        local good, value = pcall(chunk, name)
        -- Tombé : il se chargera de nouveau à la prochaine demande.
        modules[key] = good and { value = if value == nil then true else value } or nil
        if not good then error(value, 0) end
        return modules[key].value
    end
end

-- ---------------------------------------------------------------------------------------------------------------
-- Le catalogue des modèles du jeu : GetModelCatalog('vehicles' | 'peds' | 'weapons'[, langue]) rend la liste des modèles, chacun
-- { hash, model, label, category, family }. label : son nom affiché dans cette langue, à défaut celle du joueur (l'anglais au serveur) ;
-- category et family : des mots fixes ('sedan', 'cars'), que chaque ressource dit comme elle veut. model ou label vides quand on ne les
-- connaît pas. GetAllVehicleModels : les noms des véhicules.

function GetModelCatalog(kind, language)
    if language ~= nil then expect_text(language, 'GetModelCatalog (language)') end
    return report(M.catalog(expect_text(kind, 'GetModelCatalog (vehicles, peds, or weapons)'), language))
end

function GetAllVehicleModels()
    local names = {}
    for _, model in ipairs((report(M.catalog('vehicles')))) do
        if model.model ~= '' then names[#names + 1] = model.model end
    end
    return names
end

-- ---------------------------------------------------------------------------------------------------------------
-- Les valeurs gardées de la ressource : un texte, un entier ou un réel par clé, gardés
-- d'une partie à l'autre, propres à la ressource et à son côté. Une valeur garde son genre (GetResourceKvpString sur
-- un entier : nil). Les variantes « NoSync » font la même chose. Chaque changement se relit tout de suite et s'écrit
-- sur le disque en fond, groupé ; FlushResourceKvp attend l'écriture et dit son échec.

function SetResourceKvp(key, value)
    return report(M.kvp_set('s', expect_text(key, 'SetResourceKvp (key)'),
        expect_text(value, 'SetResourceKvp (value)')))
end
function SetResourceKvpInt(key, value)
    -- (Luau n'a qu'un genre de nombre : l'entier est le nombre arrondi vers le bas.)
    if type(value) == 'number' then value = math.floor(value) end
    return report(M.kvp_set('i', expect_text(key, 'SetResourceKvpInt (key)'), value))
end
function SetResourceKvpFloat(key, value)
    return report(M.kvp_set('f', expect_text(key, 'SetResourceKvpFloat (key)'), value))
end
SetResourceKvpNoSync, SetResourceKvpIntNoSync, SetResourceKvpFloatNoSync =
    SetResourceKvp, SetResourceKvpInt, SetResourceKvpFloat

function GetResourceKvpString(key)
    return report(M.kvp_get('s', expect_text(key, 'GetResourceKvpString (key)')))
end
function GetResourceKvpInt(key)
    return report(M.kvp_get('i', expect_text(key, 'GetResourceKvpInt (key)'))) or 0
end
function GetResourceKvpFloat(key)
    return report(M.kvp_get('f', expect_text(key, 'GetResourceKvpFloat (key)'))) or 0.0
end

function DeleteResourceKvp(key)
    return report(M.kvp_delete(expect_text(key, 'DeleteResourceKvp (key)')))
end
DeleteResourceKvpNoSync = DeleteResourceKvp
function FlushResourceKvp()
    return report(M.kvp_flush())
end

function StartFindKvp(prefix)
    return report(M.kvp_find(expect_text(prefix, 'StartFindKvp (prefix)')))
end
function FindKvp(handle) return report(M.kvp_next(handle)) end
function EndFindKvp(handle) return report(M.kvp_end(handle)) end

-- ---------------------------------------------------------------------------------------------------------------
-- Les appels chez une autre ressource : exports et références de fonction. La primitive rend un état : 0, fini,
-- avec les valeurs ; 1, la fonction appelée attend (Wait) et le fil appelant attend avec elle, par son jeton ;
-- 2, une erreur.

-- (Niveaux de Luau, sans appel final : suite_attente, resultat, la façade, puis le script.)
local function after_wait(ok, ...)
    if ok then return ... end
    error((...), 4)
end

-- (Toujours en retour final, comme `report` : le niveau 3 désigne le script.)
local function result(state, ...)
    if state == 0 then return ... end
    if state == 1 then
        if not co_isyieldable() then
            error("the called function is waiting (Wait): to wait for it, call it from a thread "
                .. '(CreateThread)', 3)
        end
        return after_wait(co_yield(WAITING, (...)))
    end
    error((...), 3)
end

local resource_exports = {}

exports = setmetatable({}, {
    __index = function(_, resource)
        local e = resource_exports[resource]
        if e then return e end
        expect_text(resource, 'exports (resource name)')
        local funcs = {}
        e = setmetatable({}, {
            __index = function(_, name)
                local f = funcs[name]
                if not f then
                    expect_text(name, "exports (export name)")
                    f = function(_, ...) return result(M.export_call(resource, name, ...)) end
                    funcs[name] = f
                end
                return f
            end,
            __newindex = function() error("exports: cannot write to another resource's exports", 2) end,
        })
        resource_exports[resource] = e
        return e
    end,
    __newindex = function() error("exports: declare exports with exports('name', func)", 2) end,
    __call = function(_, name, f)
        expect_text(name, "exports (export name)")
        M.export_register(name, callable(f, 'exports'))
    end,
})

-- Une fonction passée à une autre ressource y arrive sous cette forme : une table qui s'appelle
-- (`__macca_functionReference`). L'appel revient chez la ressource d'origine, arguments et retours copiés.
local reference = {
    __call = function(self, ...)
        return result(M.reference_call(rawget(self, '__macca_functionReference'), ...))
    end,
    __index = function() error("cannot index a function reference", 2) end,
    __newindex = function() error('cannot modify a function reference', 2) end,
}

-- ---------------------------------------------------------------------------------------------------------------
-- L'état global : le serveur l'écrit, tous les clients le lisent (GlobalState.cle). Chaque lecture rend une copie.

GlobalState = setmetatable({}, {
    __index = function(_, key)
        if key == 'set' then
            -- Une autre écriture : GlobalState:set(cle, valeur, repliquee).
            return function(_, c, value) return report(M.state_write(c, value)) end
        end
        return M.state_read(key)
    end,
    __newindex = function(_, key, value)
        return report(M.state_write(key, value))
    end,
})

-- ---------------------------------------------------------------------------------------------------------------
-- Les requêtes HTTP, côté serveur : PerformHttpRequest(url, function(status, body, headers, error) … end, method, data, headers, options).

if IsDuplicityVersion() then
    local pending, listening = {}, false

    function PerformHttpRequest(url, f, method, data, headers, options)
        expect_text(url, 'PerformHttpRequest (URL)')
        f = callable(f, 'PerformHttpRequest')
        if not listening then
            listening = true
            AddEventHandler('macca:http:' .. GetCurrentResourceName(), function(id, status, body, received, problem)
                local waiting = pending[id]
                pending[id] = nil
                if waiting then Macca.CreateThreadNow(function() waiting(status, body, received, problem) end) end
            end)
        end
        options = options or {}
        local id = report(M.http_request(url, method or 'GET', data, headers, options.followLocation, options.timeout))
        pending[id] = f
        return id
    end

    -- La même, dans un fil : rend status, body, headers, error.
    function PerformHttpRequestAwait(url, method, data, headers, options)
        local p = promise.new()
        PerformHttpRequest(url, function(...) p:resolve(table.pack(...)) end, method, data, headers, options)
        local answer = Macca.Await(p)
        return answer[1], answer[2], answer[3], answer[4]
    end
end

-- ---------------------------------------------------------------------------------------------------------------
-- Les bases de données, côté serveur : Database (celle de l'exploitant, commune à toutes les ressources) et Sqlite (le fichier de cette ressource).
-- Chaque fonction attend dans son fil et lève l'erreur de la base ; le serveur, lui, n'attend jamais.

if IsDuplicityVersion() then
    local pending, listening = {}, false

    local function ask(own, kind, what, values)
        if not listening then
            listening = true
            AddEventHandler('macca:database:' .. GetCurrentResourceName(), function(id, problem, ...)
                local p = pending[id]
                pending[id] = nil
                if not p then return end
                if problem then p:reject(problem) else p:resolve(table.pack(...)) end
            end)
        end
        local sent, id = M.database(own, kind, what, values)
        if not sent then error(id, 3) end
        -- La ressource s'arrête : l'écriture part, sans attente ni réponse.
        if not id then return {} end
        local p = promise.new()
        pending[id] = p
        local arrived, answer = pcall(Macca.Await, p)
        if not arrived then error(answer, 3) end
        return answer
    end

    local function base(own)
        return table.freeze({
            null = M.null,
            -- Les lignes lues, une table par ligne.
            query = function(sql, values)
                local answer = ask(own, 'query', sql, values)
                return answer[1]
            end,
            -- La première ligne, ou nil.
            single = function(sql, values)
                local answer = ask(own, 'query', sql, values)
                return answer[1][1]
            end,
            -- Le nombre de lignes changées, et le numéro de la ligne ajoutée.
            execute = function(sql, values)
                local answer = ask(own, 'execute', sql, values)
                return answer[1], answer[2]
            end,
            -- Tout ou rien : { { sql, values, changes = 1 }, … }. Rend true, ou false et l'étape qui n'a pas changé `changes` lignes.
            transaction = function(steps)
                local answer = ask(own, 'transaction', steps)
                return answer[1], answer[2]
            end,
        })
    end

    Database, Sqlite = base(false), base(true)
end

-- ---------------------------------------------------------------------------------------------------------------
-- Les états attachés : Player(id).state, Entity(e).state, LocalPlayer.state. Lire rend une copie, comme GlobalState.

do
    local server = IsDuplicityVersion()

    -- L'état dont `name` donne le nom à chaque accès : une entité reçoit son numéro réseau un peu après sa naissance.
    local function bag(name)
        return setmetatable({}, {
            __index = function(_, key)
                if key == 'set' then
                    return function(_, k, value, replicated) return report(M.bag_write(name(), k, value, replicated == true)) end
                end
                return report(M.bag_read(name(), key))
            end,
            -- Côté serveur, pour tous ; côté client, pour mon jeu seulement (state:set(cle, valeur, true) pour tous).
            __newindex = function(_, key, value) return report(M.bag_write(name(), key, value, server)) end,
        })
    end

    function Player(id)
        local name = 'player:' .. tostring(tonumber(id) or id)
        return { __data = tonumber(id), state = bag(function() return name end) }
    end

    function Entity(entity)
        local shared
        return { __data = entity, state = bag(function()
            if not shared then
                local id = NetworkGetNetworkIdFromEntity(entity)
                if id == 0 then return 'localEntity:' .. tostring(entity) end
                shared = 'entity:' .. ('%d'):format(id)
            end
            return shared
        end) }
    end

    -- La plaque d'un véhicule partagé est une clé de son état : chaque jeu la remet sur sa copie (plates.rs). Huit chiffres, capitales et
    -- espaces au plus.
    local PLATE = 'macca:plate'
    if server then
        function SetVehicleNumberPlateText(vehicle, text)
            local plate = tostring(text):match('^%s*(.-)%s*$'):upper()
            if #plate > 8 or plate:find('[^%w ]') then return false end
            Entity(vehicle).state:set(PLATE, plate, true)
            return true
        end
        function GetVehicleNumberPlateText(vehicle) return Entity(vehicle).state[PLATE] or '' end
    else
        function SetVehicleNumberPlateText(vehicle, text)
            local plate = tostring(text):upper()
            local _, written = M.plate(vehicle, plate)
            -- Les autres joueurs la voient si mon jeu simule ce véhicule ; le serveur vérifie.
            if written and NetworkGetNetworkIdFromEntity(vehicle) ~= 0 then Entity(vehicle).state:set(PLATE, plate, true) end
            return written
        end
        function GetVehicleNumberPlateText(vehicle) return (M.plate(vehicle)) or '' end
    end

    if not server then
        LocalPlayer = { state = bag(function() return 'player:' .. GetPlayerServerId(PlayerId()) end) }
    end

    function GetStateBagValue(name, key) return report(M.bag_read(name, key)) end
    function SetStateBagValue(name, key, value, replicated) return report(M.bag_write(name, key, value, replicated == true)) end
    function GetStateBagKeys(name) return report(M.bag_keys(name)) end
    function StateBagHasKey(name, key) return report(M.bag_read(name, key)) ~= nil end

    function GetPlayerFromStateBagName(name)
        local id = tonumber(expect_text(name, 'GetPlayerFromStateBagName'):match('^player:(%d+)$'))
        if server then return id and GetPlayerName(id) and id or 0 end
        -- Côté client, 0 est le joueur de ce PC : personne se dit -1, comme GetPlayerFromServerId.
        return id and GetPlayerFromServerId(id) or -1
    end

    function GetEntityFromStateBagName(name)
        local kind, id = expect_text(name, 'GetEntityFromStateBagName'):match('^(%a+):(%d+)$')
        if kind == 'entity' then return NetworkGetEntityFromNetworkId(tonumber(id)) end
        return kind == 'localEntity' and not server and tonumber(id) or 0
    end

    -- Les gardiens d'un changement. Une seule écoute par ressource, posée au premier.
    local watchers, last, listening = {}, 0, false

    local function changed(name, key, value, from, replicated)
        for cookie = 1, last do
            local w = watchers[cookie]
            -- Un nom qui finit par « : » vaut pour tous les états de ce genre ('player:').
            if w and (not w.key or w.key == key) and (not w.bag or w.bag == name or (w.bag:sub(-1) == ':' and name:sub(1, #w.bag) == w.bag)) then
                Macca.CreateThreadNow(function() w.run(name, key, value, from, replicated) end)
            end
        end
    end

    function AddStateBagChangeHandler(key, name, f)
        f = callable(f, 'AddStateBagChangeHandler')
        last = last + 1
        watchers[last] = { key = key ~= '' and key or nil, bag = name ~= '' and name or nil, run = f }
        if not listening then
            listening = true
            AddEventHandler('macca:stateChange', changed)
        end
        return last
    end

    function RemoveStateBagChangeHandler(cookie)
        watchers[cookie] = nil
    end

    -- Côté client, les listes passent par GetGamePool.
    if not server then
        function GetAllPeds() return GetGamePool('CPed') end
        function GetAllVehicles() return GetGamePool('CVehicle') end
    end

    -- Les noms courts des numéros réseau.
    function VehToNet(entity) return NetworkGetNetworkIdFromEntity(entity) end
    function NetToVeh(id) return NetworkGetEntityFromNetworkId(id) end
    PedToNet, NetToPed, ObjToNet, NetToObj, NetToEnt = VehToNet, NetToVeh, VehToNet, NetToVeh, NetToVeh
end

-- ---------------------------------------------------------------------------------------------------------------
-- Les promesses, pour attendre un résultat dans un fil (Macca.Await).

do
    -- Les états (un script peut lire p.state et p.value) : en attente ; en train de se
    -- tenir ou de se rejeter (le temps d'attendre une autre promesse) ; tenue ; rejetée.
    local PENDING, FULFILLING, REJECTING, FULFILLED, REJECTED = 0, 1, 2, 3, 4

    local promise_mt = {}
    promise_mt.__index = promise_mt

    local function is_callable(f)
        if type(f) == 'function' then return true end
        if type(f) ~= 'table' then return false end
        local mt = getmetatable(f)
        return mt ~= nil and type(rawget(mt, '__call')) == 'function'
    end

    -- Le `next` d'une valeur qui est elle-même une promesse : la nôtre, ou une table qui porte le sien.
    local function then_of(value)
        if type(value) ~= 'table' then return nil end
        if getmetatable(value) == promise_mt then return promise_mt.next end
        local then_fn = rawget(value, 'next')
        if is_callable(then_fn) then return then_fn end
        return nil
    end

    -- L'état final : les promesses à la suite reçoivent la valeur, dans l'ordre où elles ont été demandées.
    local function finish(p, fulfilled)
        p.state = fulfilled and FULFILLED or REJECTED
        local chained = p.chained
        p.chained = nil
        if chained then
            for i = 1, #chained do
                if fulfilled then chained[i]:resolve(p.value) else chained[i]:reject(p.value) end
            end
        end
    end

    local advance

    -- La valeur de p est une promesse : p attend qu'elle se conclue, puis reprend avec ce qu'elle donne.
    local function await_value(p, then_fn)
        local done = false
        local function resume(state)
            return function(value)
                if done then return end
                done = true
                p.value, p.state = value, state
                advance(p)
            end
        end
        local ok, err = pcall(then_fn, p.value, resume(FULFILLING), resume(REJECTING))
        if not ok then resume(REJECTING)(err) end
    end

    -- Fait avancer une promesse qui se tient ou se rejette, jusqu'à son état final.
    advance = function(p)
        local then_fn = then_of(p.value)
        if then_fn then
            if p.value == p then
                p.value = 'a promise cannot resolve to itself'
                return finish(p, false)
            end
            return await_value(p, then_fn)
        end
        -- La fonction donnée à `next` reçoit la valeur, et ce qu'elle rend devient la valeur de cette promesse. Une
        -- raison traitée par la fonction de rejet : la promesse est tenue. Une erreur dans la fonction : rejetée.
        local f
        if p.state == FULFILLING then f = p.on_fulfilled else f = p.on_rejected end
        p.on_fulfilled, p.on_rejected = nil, nil
        if is_callable(f) then
            local ok, returned = pcall(f, p.value)
            p.value = returned
            if not ok then return finish(p, false) end
            p.state = FULFILLING
            if then_of(returned) then return advance(p) end
        end
        return finish(p, p.state == FULFILLING)
    end

    local function settle(p, state, value)
        if p.state == PENDING then
            p.value, p.state = value, state
            advance(p)
        end
        return p
    end

    function promise_mt:resolve(value) return settle(self, FULFILLING, value) end
    function promise_mt:reject(reason) return settle(self, REJECTING, reason) end

    local function new_promise(on_fulfilled, on_rejected)
        return setmetatable({ state = PENDING, on_fulfilled = on_fulfilled, on_rejected = on_rejected }, promise_mt)
    end

    -- Rend une nouvelle promesse : tenue avec ce que rend `on_fulfilled` (ou avec la valeur, sans fonction), rejetée si
    -- celle-ci l'est et que `on_rejected` ne traite pas la raison.
    function promise_mt:next(on_fulfilled, on_rejected)
        local next_promise = new_promise(on_fulfilled, on_rejected)
        if self.state == FULFILLED then
            next_promise:resolve(self.value)
        elseif self.state == REJECTED then
            next_promise:reject(self.value)
        else
            local chained = self.chained
            if not chained then
                chained = {}
                self.chained = chained
            end
            chained[#chained + 1] = next_promise
        end
        return next_promise
    end

    promise = {}

    -- promise.new(), ou promise.new(function(p) … end) : la fonction reçoit la promesse, une erreur la rejette.
    function promise.new(f)
        local p = new_promise()
        if is_callable(f) then
            local ok, err = pcall(f, p)
            if not ok then p:reject(err) end
        end
        return p
    end

    -- Tenue avec la liste des valeurs quand toutes les promesses sont conclues ; rejetée, avec la même liste (les
    -- raisons à la place des valeurs), si l'une d'elles l'a été.
    function promise.all(promises)
        local p, results, remaining, all_fulfilled = new_promise(), {}, #promises, true
        if remaining == 0 then return p:resolve(results) end
        local function record(i, fulfilled)
            return function(value)
                results[i] = value
                if not fulfilled then all_fulfilled = false end
                remaining = remaining - 1
                if remaining == 0 then
                    if all_fulfilled then p:resolve(results) else p:reject(results) end
                end
                return value
            end
        end
        for i = 1, #promises do
            promises[i]:next(record(i, true), record(i, false))
        end
        return p
    end

    -- L'un après l'autre : f(element) rend une promesse, attendue avant de passer à l'élément suivant.
    function promise.map(elements, f)
        local p, results = new_promise(), {}
        local function step(i)
            if i > #elements then return p:resolve(results) end
            f(elements[i]):next(function(value)
                results[#results + 1] = value
                step(i + 1)
            end, function(reason) p:reject(reason) end)
        end
        step(1)
        return p
    end

    -- Conclue comme la première des promesses qui l'est.
    function promise.first(promises)
        local p = new_promise()
        for i = 1, #promises do
            promises[i]:next(function(value) p:resolve(value) end, function(reason) p:reject(reason) end)
        end
        return p
    end

    -- Attend la promesse dans un fil : rend sa valeur, ou lève sa raison.
    function Macca.Await(p)
        if not then_of(p) then error('Macca.Await: a promise (promise.new()) is expected', 2) end
        local settled, fulfilled, value = false, false, nil
        if p.state == FULFILLED or p.state == REJECTED then
            settled, fulfilled, value = true, p.state == FULFILLED, p.value
        else
            if not co_isyieldable() then
                error("Macca.Await called outside a thread: use CreateThread", 2)
            end
            local token, parked = M.token(), false
            local function record(ok)
                return function(v)
                    if settled then return end
                    settled, fulfilled, value = true, ok, v
                    if parked then M.resume(token) end
                end
            end
            p:next(record(true), record(false))
            if not settled then
                parked = true
                co_yield(WAITING, token)
            end
        end
        if not fulfilled then error(value, 2) end
        return value
    end
end

-- ---------------------------------------------------------------------------------------------------------------
-- json et msgpack.

json = {
    encode = function(value, options) return report(M.json.encode(value, options)) end,
    -- Un texte illisible : nil et le message, sans erreur.
    decode = function(text) return M.json.decode(text) end,
}

msgpack = {
    pack = function(...) return report(M.msgpack.pack(...)) end,
    unpack = function(bytes) return report(M.msgpack.unpack(bytes)) end,
}

-- ---------------------------------------------------------------------------------------------------------------
-- Les vecteurs : vector2, vector3, vector4, qu'on lit par x, y, z, w (et par groupes : v.xy, v.xyz), qu'on ne
-- modifie pas, avec leurs opérateurs ; #v est la norme.
--
-- (Luau) `vector3` est le vecteur **natif** de Luau : trois réels de 32 bits rangés dans la valeur même,
-- sans objet créé ni travail pour le ramasse-miettes, et ses opérations (+, -, *, /, ==) sont
-- faites par la machine. Sa table de genre, posée par l'hôte, ajoute #v, v.xy et l'écriture `vector3(1.0, 2.0, 3.0)`.
-- `type(v)` vaut 'vector' (celui de Luau, gardé tel quel pour ses appels rapides). vector2 et vector4, plus rares,
-- restent des tables à composantes rangées par position (`type` : 'table').

local vectors = {}
local kinds = {}
local COMPONENT_INDEX = { x = 1, y = 2, z = 3, w = 4 }
local v_create, v_magnitude = vector.create, vector.magnitude

local function to_native(v)
    return type(v) == 'vector'
end

local function is_vector(v)
    local t = type(v)
    return t == 'vector' or (t == 'table' and kinds[getmetatable(v)] ~= nil)
end

local function size_of(v)
    if to_native(v) then return 3 end
    return rawlen(v)
end

-- La composante i d'un vecteur, natif ou table.
local function component(v, i)
    if to_native(v) then
        if i == 1 then return v.x elseif i == 2 then return v.y else return v.z end
    end
    return rawget(v, i)
end

-- Un vecteur de n composantes : natif pour 3, table pour 2 et 4.
local function build(n, c)
    if n == 3 then return v_create(c[1], c[2], c[3]) end
    return setmetatable(c, vectors[n])
end

-- Une composante : un réel de 32 bits, et `.0` quand il tombe juste (`vector3(1.0, 2.5, 3.0)`).
local function component_text(x)
    local s = s_format('%.7g', x)
    if not s:find('[%.eEn]') then s = s .. '.0' end
    return s
end

-- Les groupes (`v.xy`, `v.zyx`…) d'un vecteur, natif ou table ; `nil` pour un nom qui n'en est pas un.
local function group(v, key, size)
    if type(key) ~= 'string' then return nil end
    local n = #key
    if n < 2 or n > 4 then return nil end
    local c = {}
    for i = 1, n do
        local slot = COMPONENT_INDEX[s_sub(key, i, i)]
        if slot == nil or slot > size then return nil end
        c[i] = component(v, slot)
    end
    return build(n, c)
end

-- La table de genre du vecteur natif, posée par l'hôte pour tous les vecteurs de l'état. La machine lit d'ordinaire x, y et z
-- sans passer ici, mais pas sur un chemin global compilé d'avance (`Sim.car.y`, `Sim` défini dans un autre fichier : il rendait nil).
local NATIVE_COMPONENT = { x = 1, y = 2, z = 3, X = 1, Y = 2, Z = 3 }
do
    local mt = {}
    vectors[3] = mt
    kinds[mt] = 'vector3'
    mt.__index = function(v, key)
        local slot = NATIVE_COMPONENT[key]
        if slot then return component(v, slot) end
        return group(v, key, 3)
    end
    mt.__len = function(v) return v_magnitude(v) end
    mt.__tostring = function(v)
        return 'vector3(' .. component_text(v.x) .. ', ' .. component_text(v.y) .. ', '
            .. component_text(v.z) .. ')'
    end
end

for _, size in ipairs({ 2, 4 }) do
    local mt = {}
    vectors[size] = mt
    kinds[mt] = 'vector' .. size

    mt.__index = function(v, key)
        local slot = COMPONENT_INDEX[key]
        if slot then return rawget(v, slot) end
        return group(v, key, size)
    end

    mt.__newindex = function() error('vectors are immutable: create a new vector', 2) end

    mt.__len = function(v)
        local s = 0.0
        for i = 1, size do
            local x = rawget(v, i)
            s = s + x * x
        end
        return m_sqrt(s)
    end

    mt.__eq = function(a, b)
        if getmetatable(a) ~= getmetatable(b) then return false end
        for i = 1, size do
            if rawget(a, i) ~= rawget(b, i) then return false end
        end
        return true
    end

    mt.__unm = function(v)
        local c = {}
        for i = 1, size do c[i] = -rawget(v, i) end
        return setmetatable(c, mt)
    end

    mt.__tostring = function(v)
        local c = {}
        for i = 1, size do c[i] = component_text(rawget(v, i)) end
        return 'vector' .. size .. '(' .. t_concat(c, ', ') .. ')'
    end

    -- Une opération composante par composante : entre deux vecteurs de même taille, ou un vecteur et un nombre.
    local function operation(name, f)
        mt[name] = function(a, b)
            local c = {}
            local type_a, type_b = type(a), type(b)
            if type_a == 'number' then
                for i = 1, size do c[i] = f(a, rawget(b, i)) end
            elseif type_b == 'number' then
                for i = 1, size do c[i] = f(rawget(a, i), b) end
            elseif getmetatable(a) == mt and getmetatable(b) == mt then
                for i = 1, size do c[i] = f(rawget(a, i), rawget(b, i)) end
            else
                error('a vector can\'t be combined with anything except a number or a vector of the same size', 2)
            end
            return setmetatable(c, mt)
        end
    end
    operation('__add', function(x, y) return x + y end)
    operation('__sub', function(x, y) return x - y end)
    operation('__mul', function(x, y) return x * y end)
    operation('__div', function(x, y) return x / y end)
end

-- Les composantes données à un constructeur : des nombres et des vecteurs, mis bout à bout. (Toujours appelée en
-- retour final ; Luau garde le cadre du constructeur : le niveau 3 désigne le script.)
local function components(size, ...)
    local c, n = {}, 0
    for i = 1, select('#', ...) do
        local v = (select(i, ...))
        if type(v) == 'number' then
            n = n + 1
            c[n] = v
        elseif is_vector(v) then
            for j = 1, size_of(v) do
                n = n + 1
                c[n] = component(v, j)
            end
        else
            error('vector' .. size .. ': numbers or vectors are expected, got ' .. type(v), 3)
        end
    end
    if n == 1 then
        -- Un seul nombre : toutes les composantes.
        for i = 2, size do c[i] = c[1] end
    else
        for i = n + 1, size do c[i] = 0.0 end
        for i = size + 1, n do c[i] = nil end
    end
    return build(size, c)
end

function vector2(...)
    local x, y = ...
    if select('#', ...) == 2 and type(x) == 'number' and type(y) == 'number' then
        return setmetatable({ x, y }, vectors[2])
    end
    return components(2, ...)
end

function vector3(...)
    local x, y, z = ...
    if select('#', ...) == 3 and type(x) == 'number' and type(y) == 'number' and type(z) == 'number' then
        return v_create(x, y, z)
    end
    return components(3, ...)
end

function vector4(...)
    local x, y, z, w = ...
    if select('#', ...) == 4 and type(x) == 'number' and type(y) == 'number' and type(z) == 'number'
        and type(w) == 'number' then
        return setmetatable({ x, y, z, w }, vectors[4])
    end
    return components(4, ...)
end

vec2, vec3, vec4 = vector2, vector3, vector4

function vec(...)
    local n = select('#', ...)
    if n < 2 or n > 4 then error('vec: two, three, or four numbers are expected', 2) end
    return components(n, ...)
end

-- Le vecteur de même direction et de norme 1.
function norm(v)
    if not is_vector(v) then error('norm: a vector is expected, got ' .. type(v), 2) end
    local n = #v
    if n == 0 then return v end
    return v / n
end

-- ---------------------------------------------------------------------------------------------------------------
-- La trace de la pile, sans le reste de la bibliothèque debug.

debug = { traceback = M.traceback, getinfo = M.stack_info }

-- ---------------------------------------------------------------------------------------------------------------
-- Les natives du jeu : chacune est une fonction globale à son nom, fabriquée au premier usage. Côté serveur, le
-- nom existe et dit que la native ne s'appelle que côté client.

-- (Luau : les globales de base sont figées par le bac à sable posé après le prélude ; la fonction faite au premier
-- usage se garde donc dans une table à part.)
do
    local made = {}
    -- Une erreur du chemin long, appelé par le chemin court : un étage de plus qu'ailleurs.
    local function deep(ok, ...)
        if ok then return ... end
        error((...), 4)
    end
    setmetatable(made, {
        __index = function(_, name)
            local f
            local primitive = M.native(name)
            if primitive ~= nil then
                f = M.short and M.short(name, function(...) return deep(primitive(...)) end) or function(...) return report(primitive(...)) end
            else
                -- Un ancien nom (natives/old-names.tsv) : la fonction d'aujourd'hui, et un mot à la console.
                local current = type(name) == 'string' and M.renamed(name)
                f = current and _G[current] or M.ours and type(name) == 'string' and M.ours(name) or nil
            end
            if f ~= nil then made[name] = f end
            return f
        end,
    })
    -- Une table, pas une fonction : après le premier usage, un nom se trouve sans appeler personne.
    setmetatable(_G, { __index = made })
end

if not IS_SERVER then
    -- La place en trois nombres ou un vecteur, puis la suite.
    local function placed(x, y, z, ...)
        if type(x) == 'vector' or type(x) == 'table' then return x.x, x.y, x.z, y, z, ... end
        return x, y, z, ...
    end
    -- Une entité pour tous : le serveur la numérote (son numéro réseau est bon dès le retour), ou la refuse, et elle est retirée.
    -- Sans serveur, elle reste à ce joueur.
    local function shared(name, entity)
        M.share(entity)
        while true do
            local state, why = M.sharing(entity)
            if state == 'refused' then
                print(('%s: %s'):format(name, why))
                DeleteEntity(entity)
                return 0
            end
            if state ~= 'pending' then return entity end
            Wait(0)
        end
    end
    -- CreateVehicle et CreatePed (le modèle, la position, le cap en degrés, puis « réseau » : vrai, tous
    -- les joueurs la voient ; le drapeau de mission est sans effet, le type de personnage vient du modèle). La création
    -- passe par une tâche du jeu, sur plusieurs images : à appeler dans un fil (CreateThread), qui attend son
    -- résultat. Rend le numéro de l'entité, 0 en échec (la raison à la console).
    local function creator(name, network, request, reason)
        if not request then
            print(('%s: %s'):format(name, tostring(reason)))
            return 0
        end
        while true do
            local finished, entity, why = M.task_state(request)
            if finished then
                if not entity then print(('%s: %s'):format(name, tostring(why))) end
                if entity and (network == true or network == 1) then return shared(name, entity) end
                return entity or 0
            end
            Wait(0)
        end
    end
    -- Le 8e argument : la préparation du jeu (son nom ou son empreinte), la voiture telle que le jeu la prépare. Le jeu en refuse quelques-unes à la naissance (21 sur 3 597, mesuré le 31/12/2026), et les
    -- prend sur la même voiture une fois née.
    function CreateVehicle(model, ...)
        local x, y, z, cap, network, _mission, preparation = placed(...)
        while M.model_coming(model) do Wait(0) end
        local request, reason = M.create_vehicle(model, x, y, z, cap or 0.0, preparation)
        -- Un booléen : le dernier argument du jeu précédent, sans effet.
        if not request or not preparation or preparation == true then return creator('CreateVehicle', network, request, reason) end
        local finished, entity, why
        repeat
            Wait(0)
            finished, entity, why = M.task_state(request)
        until finished
        if not entity then
            local version = type(preparation) == 'string' and GetHashKey(preparation) or preparation
            entity = DoesVehiclePresetMatchModel(model, version) and creator('CreateVehicle', false, M.create_vehicle(model, x, y, z, cap or 0.0)) or 0
            if entity == 0 then
                print(('CreateVehicle: %s'):format(tostring(why)))
                return 0
            end
            ApplyVehiclePreset(entity, version)
        end
        if network == true or network == 1 then return shared('CreateVehicle', entity) end
        return entity
    end
    function CreatePed(_type, model, ...)
        local x, y, z, cap, network = placed(...)
        return creator('CreatePed', network, M.create_ped(model, x, y, z, cap or 0.0))
    end
    -- CreateObject : la place du pivot, puis « réseau » : vrai, tous les joueurs le voient. Le modèle se charge d'abord s'il le
    -- faut, 5 s au plus.
    function CreateObject(model, ...)
        local x, y, z, network = placed(...)
        local limit = GetGameTimer() + 5000
        if not HasModelLoaded(model) then M.lend_model(model) end
        while not HasModelLoaded(model) do
            local why = M.model_failure(model) or GetGameTimer() > limit and 'did not load in time'
            if why then
                print(('CreateObject: the model %s %s'):format(tostring(model), why))
                return 0
            end
            Wait(0)
        end
        return creator('CreateObject', network, M.create_object(model, x, y, z))
    end
    CreateObjectNoOffset = CreateObject
    -- Le jeu laisse de côté, sans rien dire, les pièces d'une autre arme. Dit une fois par arme.
    local told_weapons = {}
    local function tell_pieces(name, weapon, request)
        local taken, asked = M.weapon_pieces(request)
        if not taken or told_weapons[weapon] or taken == asked then return end
        told_weapons[weapon] = true
        print(('%s: %s: %d of its %d components were left out by the game (they belong to another weapon, or two share a place)'):format(name, tostring(weapon), asked - taken, asked))
    end
    -- CreateWeaponObject : une arme du catalogue posée dans le monde, montée avec ces pièces. Chez ce joueur seulement.
    function CreateWeaponObject(weapon, ...)
        local x, y, z, components = placed(...)
        local request, reason = M.create_weapon_object(weapon, x, y, z, components)
        local object = creator('CreateWeaponObject', false, request, reason)
        if object ~= 0 then tell_pieces('CreateWeaponObject', weapon, request) end
        return object
    end
    -- ChangePlayerPed (le joueur, le personnage) : le joueur prend le
    -- contrôle de ce personnage, tout de suite. Rend vrai si c'est fait, sinon faux (la raison à la console).
    function ChangePlayerPed(_player, ped)
        local changed, reason = M.change_player(ped or 0)
        if not changed then print(('ChangePlayerPed: %s'):format(tostring(reason))) end
        return changed
    end
    -- SetPlayerModel : le joueur devient un personnage neuf de ce modèle, à la même place ou au même siège, et
    -- l'ancien disparaît. La demande du jeu (SET_PLAYER_MODEL) reste dans une file que cette version ne lit pas. À appeler dans un fil ;
    -- PlayerPedId() change. Rend vrai si c'est fait, sinon faux (la raison à la console).
    function SetPlayerModel(_player, model)
        local old = PlayerPedId()
        local place, heading = GetEntityCoords(old), GetEntityHeading(old)
        local vehicle, seat = GetVehiclePedIsUsing(old), nil
        for i = -1, vehicle ~= 0 and 15 or -2 do
            if GetPedInVehicleSeat(vehicle, i) == old then seat = i break end
        end
        local ped = CreatePed(4, model, place.x, place.y, place.z, heading)
        if ped == 0 then return false end
        if not ChangePlayerPed(0, ped) then
            DeleteEntity(ped)
            return false
        end
        -- Le jeu garde son personnage principal malgré DeleteEntity : à l'écart, l'ancien ne gêne ni ne se voit.
        SetEntityVisible(old, false)
        SetEntityCollision(old, false, false, false)
        FreezeEntityPosition(old, true)
        DeleteEntity(old)
        local limit = GetGameTimer() + 500
        while DoesEntityExist(old) and GetGameTimer() < limit do Wait(0) end
        if seat and DoesEntityExist(vehicle) then
            TaskWarpPedIntoVehicle(ped, vehicle, seat)
        else
            SetEntityCoordsNoOffset(ped, place, false, false, false, 0.0)
            SetEntityHeading(ped, heading)
        end
        return true
    end
    -- Un nom, ou son empreinte, sans signe.
    local function as_hash(name) return (type(name) == 'string' and GetHashKey(name) or tonumber(name) or 0) % 4294967296 end
    -- SetPedOutfit : met une tenue au personnage (son nom, ou le code que rend GetEquippedOutfitForPed ; sans elle, celle
    -- qu'il porte déjà, à mettre vraiment : un personnage créé par CreatePed reste invisible sans elle). Par une tâche du
    -- jeu, sur quelques images : la fonction rend la main tout de suite, un échec se dit à la console.
    -- Juste après CreatePed, le jeu perd parfois la première demande (6 fois sur 32, 23/12/2026) : redemandée jusqu'à ce qu'il la porte.
    local dressing = {}
    function SetPedOutfit(ped, outfit)
        ped = ped or 0
        local wanted, turn = outfit and as_hash(outfit), {}
        local function worn() return not wanted or (GetEquippedOutfitForPed(ped) or 0) % 4294967296 == wanted end
        dressing[ped] = turn
        -- Elle remplace tout : ce que SetPedClothes apportait encore ne vient plus, et ce qu'on lui demande ensuite se met par-dessus elle.
        M.outfit_coming(ped, 5000)
        CreateThread(function()
            local reason
            for try = 1, 12 do
                local request
                request, reason = M.ped_outfit(ped, wanted)
                while request do
                    local finished, why = M.task_done(request)
                    if finished then
                        reason, request = why, nil
                    else
                        Wait(0)
                    end
                end
                local limit = GetGameTimer() + 250
                while not reason and not worn() and GetGameTimer() < limit do Wait(0) end
                -- Une autre tenue demandée depuis, ou plus personne : celle-ci ne compte plus.
                if reason or worn() or dressing[ped] ~= turn or not DoesEntityExist(ped) then break end
                if try == 12 then reason = 'this ped has no such outfit' end
            end
            if dressing[ped] == turn then
                dressing[ped] = nil
                M.outfit_coming(ped, 0)
            end
            if reason then print(('SetPedOutfit: %s'):format(tostring(reason))) end
        end)
    end
    -- GetGamePool('CPed' | 'CVehicle') : les personnages ou les véhicules présents, dans une liste neuve. Les objets se comptent par milliers, et chacun
    -- donné à un script coûte une fiche au jeu : ils se cherchent autour d'un endroit.
    function GetGamePool(name)
        if name == 'CPed' then return M.entity_pool(false) end
        if name == 'CVehicle' then return M.entity_pool(true) end
        if name == 'CObject' then
            error("GetGamePool: 'CObject' is not available on the client, there are thousands of them: GetEntitiesNearPoint gives those around a place", 2)
        end
        error(("GetGamePool: '%s' is not available, expected 'CPed' or 'CVehicle'"):format(tostring(name)), 2)
    end
    -- GetPedClothes : les pièces de vêtement que porte un personnage, { { kit, variante, place, nom }, … } (les deux personnages de l'histoire sont habillés
    -- par pièces). SetPedClothes : les met par des tâches du jeu, sans attendre ; un échec se dit à la console.
    function GetPedClothes(ped)
        return M.ped_clothes(ped or 0, false)
    end
    -- Ses cheveux, sa barbe, son visage et sa peau, de la même forme : une coiffure se pose avec SetPedClothes.
    function GetPedBodyParts(ped)
        return M.ped_clothes(ped or 0, true)
    end
    -- Le jeu garde 22 pièces posées à part sur un personnage : ce qu'il porte déjà est laissé, et le plus visible passe d'abord. Pour une même place, la dernière demandée l'emporte, même quand une plus
    -- ancienne attend encore que le jeu la charge.
    -- Une pièce se donne par son nom (`tie_front_shrug_black_crochet`), dans la version faite pour ce corps, ou par ses numéros.
    function SetPedClothes(ped, pieces)
        if type(pieces) == 'string' then pieces = { pieces } end
        local flat, male = {}, nil
        for _, piece in ipairs(pieces or {}) do
            local kit, state
            if type(piece) == 'table' then
                kit, state = piece[1] or 0, piece[2] or 0
            else
                if male == nil and IsPedMale then male = IsPedMale(ped or 0) end
                kit, state = M.piece_named(expect_text(piece, 'SetPedClothes (name of a piece)'), male)
                if not kit then print(("SetPedClothes: no piece is called '%s'"):format(piece)) end
            end
            if kit then
                flat[#flat + 1] = kit
                flat[#flat + 1] = state
            end
        end
        if #flat == 0 then return end
        local function said(reason) print(('SetPedClothes: %s'):format(tostring(reason))) end
        local request, unknown = M.dress(ped or 0, flat)
        if not request then return said(unknown) end
        CreateThread(function()
            repeat
                Wait(0)
                local finished, reasons = M.dressed(request)
                for _, reason in ipairs(reasons) do said(reason) end
            until finished
        end)
    end
    -- Retirer une pièce vaut aussi pour celle qui arrive encore. Le jeu perdait ce qui se met juste après : le pont tient l'ordre.
    function RemoveOutfitKitFromPed(ped, kit) M.undress(ped or 0, as_hash(kit)) end
    -- Une arme donnée n'est à personne : elle se reprend. Celles que le jeu a remises à un personnage (le pistolet du départ, l'arme d'un garde) lui
    -- appartiennent : l'inventaire refuse qu'elles sortent. Il lâche celle qu'il porte, et elle s'efface. `wanted` : cette arme, sinon toutes, sauf les outils.
    local OWNED, TOOL, BARE = 0x7A78C04D, 0xC4DE1C03, 0x5595784F -- slotid_owned_weapons_0, slotid_tool, weaponspec_unarmed_default
    local function rounds(ped, kind) return kind ~= 0 and GetPedAmmoByType(ped, kind) or 0 end
    local function places_of(ped)
        local places = {}
        for place = 0, 17 do
            local has, guid = GetPedWeaponGuidAtAttachPoint(ped, place, false)
            if has then places[guid] = place end
        end
        return places
    end
    -- Lâchée, elle emporte son chargeur : les balles lui reviennent.
    local function let_go(ped, kind, place)
        local ammo = GetPedAmmoTypeFromWeapon(ped, kind)
        local had = rounds(ped, ammo)
        local dropped = MakePedDropWeapon(ped, true, place, false, false)
        if dropped ~= 0 then DeleteEntity(dropped) end
        if had > 0 then SetPedAmmoByType(ped, ammo, had) end
    end
    -- Les armes de son inventaire : { numéro, empreinte, remise par le jeu }.
    local function carried(ped, wanted)
        local inventory, leaving = InventoryGetInventoryIdFromPed(ped), {}
        if inventory == -1 then return leaving end
        local queue = { GetCharacterInventoryItemGuid(inventory) }
        while #queue > 0 do
            local parent = table.remove(queue)
            local there, record = InventoryGetInventoryItem(inventory, parent)
            -- La fiche d'un objet : son numéro (16 octets), son empreinte, son contenant (16), sa case, et à 56 combien il en contient.
            for child = 0, (there and string.unpack('<I4', record, 57) or 0) - 1 do
                local good, item = InventoryGetInventoryItemChild(inventory, parent, child)
                if good then
                    local guid, kind, slot = item:sub(1, 16), string.unpack('<I4', item, 17), string.unpack('<I4', item, 37)
                    if not IsWeaponValid(kind) then
                        if string.unpack('<I4', item, 57) > 0 then queue[#queue + 1] = guid end
                    elseif kind ~= BARE and (kind == wanted or not wanted and slot ~= TOOL) then
                        leaving[#leaving + 1] = { guid, kind, slot == OWNED }
                    end
                end
            end
        end
        return leaving
    end
    local function take_weapons(ped, wanted)
        local places, late, owned = places_of(ped), {}, 0
        for _, weapon in ipairs(carried(ped, wanted)) do
            local guid, kind = weapon[1], weapon[2]
            owned = owned + (weapon[3] and 1 or 0)
            if not weapon[3] then
                RemoveWeaponFromPedByGuid(ped, guid)
            elseif places[guid] then
                let_go(ped, kind, places[guid])
            elseif HasPedGotWeapon(ped, kind) then
                late[#late + 1] = weapon
            end
        end
        -- Un garde sur six reçoit les armes de son modèle quelques images après sa naissance (7 sur 40, 23/12/2026) : rien du jeu sur lui encore, on y regarde pendant une seconde et demie. Celles que le
        -- script lui donne entre-temps ne sont pas au jeu : elles restent.
        local births = owned == 0 and ped ~= PlayerPedId() and GetGameTimer() + 1500 or 0
        if #late == 0 and births == 0 then return end
        -- Un garde qui vient d'arriver a ses armes dans son inventaire, mais elles ne s'accrochent à lui qu'au bout d'une seconde environ, plus tard sur un PC chargé, et le jeu ne les lâche pas avant.
        CreateThread(function()
            local till, look, known = GetGameTimer() + 10000, 0, {}
            while (#late > 0 or GetGameTimer() < births) and GetGameTimer() < till and DoesEntityExist(ped) do
                Wait(50)
                look = look + 1
                if GetGameTimer() < births and look % 2 == 0 then
                    for _, weapon in ipairs(carried(ped, wanted)) do
                        if weapon[3] and not known[weapon[1]] then
                            known[weapon[1]], late[#late + 1] = true, weapon
                        end
                    end
                end
                local now = places_of(ped)
                for i = #late, 1, -1 do
                    local place = now[late[i][1]]
                    if place then
                        let_go(ped, late[i][2], place)
                        table.remove(late, i)
                    end
                end
            end
        end)
    end
    function RemoveWeaponFromPed(ped, weapon) take_weapons(ped, as_hash(weapon)) end
    function RemoveAllPedWeapons(ped) take_weapons(ped) end
    -- GiveWeaponToPed (le personnage, l'arme, les munitions en plus, l'avoir en main ; la cacher est sans effet),
    -- et en sixième les pièces qu'elle porte et garde. Le don passe par une tâche du jeu, sur quelques images : la fonction rend
    -- la main tout de suite, les dons se font un à un, un échec se dit à la console.
    local gives, giving = {}, false
    -- Les munitions du don s'ajoutent à celles que le personnage avait de ce genre ; pour en baisser le compte, le jeu veut une raison.
    local function load_weapon(ped, weapon, want)
        local kind = GetPedAmmoTypeFromWeapon(ped, weapon)
        if kind == 0 then return end
        if want < rounds(ped, kind) then SetPedAmmoByType(ped, kind, want, 'USED') else SetPedAmmoByType(ped, kind, want) end
    end
    function GiveWeaponToPed(ped, weapon, ammo, _, equip, components)
        gives[#gives + 1] = { ped = ped or 0, weapon = weapon, ammo = tonumber(ammo), equip = equip == true, components = components }
        if giving then return end
        giving = true
        CreateThread(function()
            while #gives > 0 do
                local d = table.remove(gives, 1)
                while M.weapon_coming(d.weapon) do Wait(0) end
                -- Une arme qu'il a déjà garderait ses pièces : elle laisse la place à celle-ci.
                if d.components and HasPedGotWeapon(d.ped, d.weapon) then RemoveWeaponFromPed(d.ped, d.weapon) end
                local request, reason = M.give_weapon(d.ped, d.weapon, d.components)
                -- La demande est prise : le personnage et l'arme existent, et le jeu ne l'a pas encore faite.
                local had = request and d.ammo and rounds(d.ped, GetAmmoRecommendedTypeForWeapon(d.weapon)) or 0
                local gift = request
                while request do
                    local finished, why = M.task_done(request)
                    if finished then
                        reason, request = why, nil
                    else
                        Wait(0)
                    end
                end
                if reason then
                    print(('GiveWeaponToPed: %s'):format(tostring(reason)))
                else
                    tell_pieces('GiveWeaponToPed', d.weapon, gift)
                    if d.ammo then load_weapon(d.ped, d.weapon, had + math.max(0, math.floor(d.ammo))) end
                    if d.equip then SetCurrentPedWeapon(d.ped, d.weapon, true) end
                end
            end
            giving = false
        end)
    end
    Macca.InvokeNative = function(...) return report(M.invoke(...)) end
    for name, marker in pairs(M.markers) do
        Macca[name] = function() return marker end
    end
    Macca.EntityRef = M.entity_ref
    -- (Luau) Un réel qui tombe juste (`1.0`) passerait en entier dans l'appel bas niveau : `Macca.Float(1.0)`.
    Macca.Float = M.float_marker

    -- Le mien par PlayerPedId ; celui d'un autre joueur présent ici par son indice (GetActivePlayers), 0 sinon.
    local ped_of = GetPlayerPed
    function GetPlayerPed(player)
        if player == -1 or player == PlayerId() then return PlayerPedId() end
        return ped_of(player)
    end
    local index_of = NetworkGetPlayerIndexFromPed
    function NetworkGetPlayerIndexFromPed(ped)
        if ped ~= 0 and ped == PlayerPedId() then return PlayerId() end
        return index_of(ped)
    end

    -- L'interface web (NUI) : la page de la ressource (ui_page) reçoit SendNUIMessage
    -- par window.addEventListener('message'), et ses fetch('https://<ressource>/<nom>') arrivent aux gestionnaires de
    -- RegisterNUICallback, avec le corps et la fonction de réponse. SetNuiFocus donne à la page le clavier et la
    -- souris (le pointeur se montre, le jeu ne reçoit plus rien, sauf SetNuiFocusKeepInput).
    function SendNuiMessage(json_text)
        expect_text(json_text, 'SendNuiMessage (JSON message)')
        return report(M.page_message(json_text))
    end

    function SendNUIMessage(message)
        local ok, text = M.json.encode(message)
        if not ok then error('SendNUIMessage: ' .. tostring(text), 2) end
        return report(M.page_message(text))
    end

    function RegisterNuiCallbackType(name)
        expect_text(name, 'RegisterNuiCallbackType (callback name)')
    end

    function RegisterNUICallback(name, f)
        expect_text(name, 'RegisterNUICallback (callback name)')
        return AddEventHandler('__macca_nui:' .. name, callable(f, 'RegisterNUICallback'))
    end

    -- Les raccourcis : la touche par défaut lance la commande, comme tapée dans la console ; « +nom » à
    -- l'appui et « -nom » au relâchement. Une touche par appareil : 'keyboard', 'mouse_button', 'pad_digitalbutton'.
    function RegisterKeyMapping(command, description, device, default_key)
        return report(M.key_mapping(command, description, device, default_key))
    end

    local function truthy(v) return v == true or (type(v) == 'number' and v ~= 0) end
    local focus, keep = false, false
    function SetNuiFocus(keyboard, mouse)
        focus = truthy(keyboard)
        M.page_focus(focus, truthy(mouse))
    end
    function SetNuiFocusKeepInput(g)
        keep = truthy(g)
        M.page_keep(keep)
    end
    function IsNuiFocused() return focus end

    -- L'écran de chargement : celui du jeu (la native) et celui du serveur avec lui, sauf s'il attend sa ressource
    -- (loadscreen_manual_shutdown) ; la page seule, même dans ce cas ; un message pour la page (du JSON), faux s'il
    -- n'est plus là. Sinon, le pont le ferme quand le joueur est arrivé.
    function ShutdownLoadingScreen()
        local native = M.native('ShutdownLoadingScreen')
        if native then report(native()) end
        M.loadscreen_close(false)
    end
    function ShutdownLoadingScreenNui() M.loadscreen_close(true) end
    function SendLoadingScreenMessage(json_text)
        expect_text(json_text, 'SendLoadingScreenMessage (JSON message)')
        return report(M.loadscreen_message(json_text))
    end

    -- L'affichage du jeu, par emplacement de visibilité (0 à 124 ; mini-carte 34, réticule 36, étoiles 37…) : caché pour
    -- ce tick, à redire à chaque tick ; ou caché une fois pour toutes (SetHudComponentHidden,
    -- DisplayRadar pour la mini-carte) jusqu'à la levée ou l'arrêt de la ressource.
    function HideHudComponentThisFrame(component)
        return report(M.hud_hide(component, true, true))
    end
    function SetHudComponentHidden(component, hidden)
        return report(M.hud_hide(component, truthy(hidden), false))
    end
    function DisplayRadar(shown)
        return report(M.hud_hide(34, not truthy(shown), false))
    end
    function IsNuiFocusKeepingInput() return keep end
    -- Le menu pause du jeu, ouvert par le joueur.
    function IsPauseMenuActive() return report(M.pause_menu()) end
    -- Le joueur ne peut plus l'ouvrir : pour ce tick, à redire à chaque tick ; ou jusqu'à la levée ou l'arrêt de la
    -- ressource. Déjà ouvert, il se ferme comme d'habitude.
    function DisableFrontendThisFrame() return report(M.pause_menu_off(true, true)) end
    function SetPauseMenuDisabled(disabled) return report(M.pause_menu_off(truthy(disabled), false)) end

    -- Un trajet du GPS par une liste de points, sur la mini-carte et la carte : d'un point à l'autre par les routes (MultiRoute), ou la ligne telle
    -- quelle (CustomRoute). Un seul par joueur, le dernier demandé ; il se retire avec la ressource. Les noms sont ceux du jeu précédent.
    local blip_shown, blip_colors = nil, {}
    local function gps_route(kind, by_roads)
        local points, colour = {}, nil
        local function start(color) points, colour = {}, color end
        local function add(x, y, z)
            if type(x) == 'vector' then x, y, z = x.x, x.y, x.z end
            if type(x) ~= 'number' or type(y) ~= 'number' or type(z) ~= 'number' then
                error(('AddPointToGps%sRoute: three numbers or a vector3 are expected'):format(kind), 2)
            end
            table.insert(points, x)
            table.insert(points, y)
            table.insert(points, z)
        end
        local function render(shown)
            if truthy(shown) and #points == 0 then
                error(('SetGps%sRouteRender: add points to the route first (AddPointToGps%sRoute)'):format(kind, kind), 2)
            end
            blip_shown = nil
            report(M.gps_route(truthy(shown) and points or {}, colour, by_roads))
        end
        local function clear()
            points, colour = {}, nil
            report(M.gps_route({}))
        end
        return start, add, render, clear
    end
    StartGpsMultiRoute, AddPointToGpsMultiRoute, SetGpsMultiRouteRender, ClearGpsMultiRoute = gps_route('Multi', true)
    StartGpsCustomRoute, AddPointToGpsCustomRoute, SetGpsCustomRouteRender, ClearGpsCustomRoute = gps_route('Custom', false)
    -- Le trajet vers un repère de la carte, qui le suit ; à la place de celui par points, s'il y en a un.
    function SetBlipRoute(blip, shown)
        if truthy(shown) then
            report(M.gps_blip(blip, blip_colors[blip]))
            blip_shown = blip
        elseif blip_shown == blip then
            blip_shown = nil
            report(M.gps_route({}))
        end
    end
    function SetBlipRouteColour(blip, color)
        blip_colors[blip] = color
        if blip_shown == blip then report(M.gps_blip(blip, color)) end
    end

    -- Le volume de toute la musique du jeu (courses, missions, radio), en décibels sous le sien : 0 le sien, -99 coupée ; fondu en secondes. Le
    -- dernier demandé vaut ; il se rend avec la ressource.
    function SetMusicVolume(volume, fade) return report(M.music_volume(volume, fade)) end

    -- Un portrait de studio fait par le jeu : la tête et les épaules d'un personnage, sa tenue, fond transparent (portraits.rs). À appeler dans un fil : deux à trois secondes.
    -- Quatre à la fois, toutes ressources comprises ; il se rend avec la ressource.
    local MOODS = { serious = 0, friendly = 1, neutral = 2, aggressive = 3 }
    function CreatePedPortrait(ped, expression)
        local mood = expression == nil and 0 or MOODS[expression]
        if not mood then error("argument 2 (expression): 'serious', 'friendly', 'neutral' or 'aggressive' is expected", 2) end
        local portrait = report(M.portrait_ask(ped, mood))
        while true do
            local image = report(M.portrait_image(portrait))
            if image then return portrait end
            if image == false then
                report(M.portrait_leave(portrait))
                print('CreatePedPortrait: the game did not make this portrait: is this character still there?')
                return 0
            end
            Wait(0)
        end
    end
    -- À chaque image, comme DrawSprite : le milieu, puis la taille, en parts de l'écran.
    function DrawPedPortrait(portrait, x, y, width, height, alpha)
        local image = report(M.portrait_image(portrait))
        if not image then return false end
        DrawSpriteUv(image, 0xA6700457, x, y, width, height, 0.0, 255, 255, 255, alpha or 255, 0.0, 0.0, 1.0, 1.0)
        return true
    end
    function DeletePedPortrait(portrait) report(M.portrait_leave(portrait)) end

    -- Un programme du jeu (un de ses scripts) coupé jusqu'à ce qu'on le rende ou que la ressource s'arrête : un défi qui se lance
    -- par-dessus une course. À couper avant qu'il commence : coupé en plein travail, il laisse à l'écran ce qu'il y a mis.
    function SetGameScriptEnabled(program, enabled)
        report(M.game_script(program, truthy(enabled)))
        return true
    end

    -- Un texte du jeu (un onglet du menu pause, un repère, une consigne) changé pour ce joueur, jusqu'à ce qu'on le rende (nil) ou que la ressource s'arrête.
    function SetGameText(label, text) return report(M.game_text(label, text)) end

    -- Les couches du monde par leur nom ; leur numéro se calcule du nom. Un numéro en texte ('0x…') passe tel quel.
    local function layer(name, what)
        expect_text(name, what)
        if name:match('^0[xX]%x+$') then return name end
        return report(M.layer_id(name:lower()))
    end
    function RequestIpl(name) RequestIplHash(layer(name, 'RequestIpl (name of a layer)')) end
    function RemoveIpl(name) RemoveIplHash(layer(name, 'RemoveIpl (name of a layer)')) end
    function IsIplActive(name) return IsIplActiveHash(layer(name, 'IsIplActive (name of a layer)')) end
    -- Le sol où marchent les personnages, dans un lieu posé par une couche : par son nom aussi (minigame_survivor pour la ville survivor_city).
    for _, name in ipairs({ 'NavmeshActivateSwap', 'NavmeshDeactivateSwap', 'NavmeshIsSwapActive' }) do
        _G[name] = function(swap)
            return report(M.native(name)(type(swap) == 'string' and layer(swap, name) or swap))
        end
    end
end

return { vectors = vectors, reference = reference }
