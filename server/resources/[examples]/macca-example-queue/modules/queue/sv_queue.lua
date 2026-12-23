-- Authors : Macca
-- Date    : 2026-12-23
-- Desc    : la file d'attente d'un serveur plein

-- La file avance chaque seconde, tant que quelqu'un attend.
local EVERY_MS = 1000
-- Un texte se redit au moins chaque minute : après cinq sans nouvelles, le serveur renverrait le joueur.
local AGAIN_MS = 60000
-- Les places du serveur (server.cfg). Ceux qui attendent n'en prennent pas : network_maxWaiting dit combien peuvent attendre en plus.
local SLOTS = GetConvarInt('network_maxPlayers', 64)

-- Ce que la file a gardé en redémarrant (plus bas) : personne n'y perd son rang.
local before = json.decode(GetResourceKvpString('line') or '{}')
DeleteResourceKvp('line')

-- Ceux qui attendent, dans l'ordre où ils entreront ; `number` est leur ticket.
local line = {}
local lastNumber = before.lastNumber or 0
local moving = false
-- Ceux qu'on a laissés entrer et qui ne sont pas encore joueurs : une autre ressource peut les retenir. [joueur] = true
local entering = {}
-- Après une coupure : les places de jeu gardées, [identité] = jusqu'à quand (os.time) ; et les tickets, [identité] = { number, till }.
local seats, tickets = before.seats or {}, before.tickets or {}

local function text(language, key, ...)
    local words = Locales[language] and Locales[language][key] or Locales.en[key]
    return words:format(...)
end

-- Pour la console : la langue du serveur (server_locale).
local function say(key, ...)
    print(text(GetConvar('server_locale', 'en'):sub(1, 2), key, ...))
end

local function priorityOf(player)
    for _, p in ipairs(Config.Priorities) do
        if IsPlayerAceAllowed(player, p.right) then return p.priority end
    end
    return 0
end

-- Les places prises : les joueurs, ceux qui entrent, et celles qu'on garde.
local function placesTaken()
    local taken = GetNumPlayerIndices()
    for player in pairs(entering) do
        if GetPlayerName(player) then taken = taken + 1 else entering[player] = nil end
    end
    for _ in pairs(seats) do taken = taken + 1 end
    return taken
end

local function letIn(entry)
    if entry.identity then seats[entry.identity] = nil end
    entering[entry.player] = true
    entry.deferrals.done()
end

-- Sa place, dès qu'elle change, dans sa langue.
local function tell(entry, rank, now)
    local words = rank == 1 and text(entry.language, 'next') or text(entry.language, 'position', rank, #line)
    if words == entry.said and now - entry.saidAt < AGAIN_MS then return end
    entry.said, entry.saidAt = words, now
    entry.deferrals.update(words)
end

local function forget()
    local now = os.time()
    for identity, till in pairs(seats) do
        if now >= till then seats[identity] = nil end
    end
    for identity, ticket in pairs(tickets) do
        if now >= ticket.till then tickets[identity] = nil end
    end
end

-- Son ticket l'attend, s'il a une identité.
local function keepTicket(entry)
    if entry.identity then tickets[entry.identity] = { number = entry.number, till = os.time() + Config.KeepSeconds } end
end

local function turn()
    forget()
    -- Partis pendant qu'ils attendaient.
    for i = #line, 1, -1 do
        local entry = line[i]
        if not GetPlayerName(entry.player) then
            table.remove(line, i)
            keepTicket(entry)
        end
    end
    for i = #line, 1, -1 do
        local entry = line[i]
        local ticket = entry.identity and tickets[entry.identity]
        if ticket then
            entry.number = math.min(entry.number, ticket.number)
            tickets[entry.identity] = nil
        end
        -- Sa place de jeu l'attendait : il la reprend, même quand le serveur est plein.
        if entry.identity and seats[entry.identity] then letIn(table.remove(line, i)) end
    end
    table.sort(line, function(a, b)
        if a.priority ~= b.priority then return a.priority > b.priority end
        return a.number < b.number
    end)
    while #line > 0 and placesTaken() < SLOTS do letIn(table.remove(line, 1)) end
    for rank, entry in ipairs(line) do tell(entry, rank, GetGameTimer()) end
end

local function move()
    if #line == 0 then
        moving = false
        return
    end
    -- Le tour suivant d'abord : une erreur dans celui-ci ne fige pas la file.
    SetTimeout(EVERY_MS, move)
    turn()
end

AddEventHandler('playerConnecting', function(name, _, deferrals)
    local player = source
    deferrals.defer()
    lastNumber = lastNumber + 1
    line[#line + 1] = {
        player = player,
        name = name,
        identity = GetPlayerIdentifierByType(player, 'macca'),
        language = GetPlayerLanguage(player),
        priority = priorityOf(player),
        number = lastNumber,
        since = GetGameTimer(),
        deferrals = deferrals,
    }
    -- Une place libre et personne devant lui : il entre tout de suite.
    turn()
    if #line > 0 and not moving then
        moving = true
        SetTimeout(EVERY_MS, move)
    end
end)

AddEventHandler('playerJoining', function()
    entering[source] = nil
end)

AddEventHandler('playerDropped', function(_, _, why)
    -- 5 : sa connexion ou son jeu est tombé. Les autres sont partis pour de bon.
    local identity = why == 5 and GetPlayerIdentifierByType(source, 'macca')
    if identity then seats[identity] = os.time() + Config.KeepSeconds end
end)

-- La file redémarre : ceux qui attendent frappent de nouveau à la porte, et retrouvent leur rang.
AddEventHandler('onResourceStop', function(name)
    if name ~= GetCurrentResourceName() then return end
    for _, entry in ipairs(line) do keepTicket(entry) end
    SetResourceKvp('line', json.encode({ lastNumber = lastNumber, seats = seats, tickets = tickets }))
end)

-- « queue » à la console : qui attend, et depuis quand.
RegisterCommand('queue', function()
    say('summary', placesTaken(), SLOTS, #line)
    for rank, entry in ipairs(line) do
        say('row', rank, entry.name, entry.priority, (GetGameTimer() - entry.since) // 60000)
    end
end, true)
