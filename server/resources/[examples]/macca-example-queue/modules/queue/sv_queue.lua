-- Authors : Macca
-- Date    : 2026-12-23
-- Desc    : the queue of a full server

-- The line moves every second, as long as somebody waits.
local EVERY_MS = 1000
-- A text is said again at least every minute: after five without news, the server would send the player away.
local AGAIN_MS = 60000
-- A game went down while it was loading: the launcher starts it again by itself, in a few seconds. Its slot waits that long.
local BACK_SECONDS = 20
-- The slots of the server (config_sv.cfg). Those who wait take none: network_maxWaiting says how many more may wait.
local SLOTS = GetConvarInt('network_maxPlayers', 64)

-- What the queue kept while it restarted (see below): nobody loses their place in line.
local before = json.decode(GetResourceKvpString('line') or '{}')
DeleteResourceKvp('line')

-- Those who wait, in the order they will get in; `number` is their ticket.
local line = {}
local lastNumber = before.lastNumber or 0
local moving = false
-- Those we let in who are not players yet: their game is starting, or another resource still holds them. [player] = { entry, since = when (os.time) }
local entering = {}
-- After a lost connection: the slots we keep, [identity] = until when (os.time); and the tickets, [identity] = { number, till }.
local seats, tickets = before.seats or {}, before.tickets or {}

local function text(language, key, ...)
    local words = Locales[language] and Locales[language][key] or Locales.en[key]
    return words:format(...)
end

-- For the console: the language of the server (server_locale).
local function say(key, ...)
    print(text(GetConvar('server_locale', 'en'):sub(1, 2), key, ...))
end

local function priorityOf(player)
    for _, p in ipairs(Config.Priorities) do
        if IsPlayerAceAllowed(player, p.right) then return p.priority end
    end
    return 0
end

-- Their ticket waits for them, if they have an identity.
local function keepTicket(entry)
    if entry.identity then tickets[entry.identity] = { number = entry.number, till = os.time() + Config.KeepSeconds } end
end

-- Those whose game went down while it was loading: their slot waits a moment, then their place in line. A game that never came already had network_arrivalSeconds: its slot goes to the next one.
local function settle()
    local now, arrival = os.time(), GetConvarInt('network_arrivalSeconds', 180)
    for player, e in pairs(entering) do
        if not GetPlayerName(player) then
            entering[player] = nil
            keepTicket(e.entry)
            if e.entry.identity and now - e.since < arrival then seats[e.entry.identity] = now + BACK_SECONDS end
        end
    end
end

-- The slots taken: the players, those who are getting in, and the ones we keep.
local function placesTaken()
    settle()
    local taken = GetNumPlayerIndices()
    for _ in pairs(entering) do taken = taken + 1 end
    for _ in pairs(seats) do taken = taken + 1 end
    return taken
end

local function letIn(entry)
    if entry.identity then seats[entry.identity] = nil end
    entering[entry.player] = { entry = entry, since = os.time() }
    entry.deferrals.done()
end

-- Their place in line, as soon as it changes, in their language.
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

local function turn()
    forget()
    settle()
    -- Gone while they were waiting.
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
        -- Their slot was waiting for them: they take it back before anyone else. Someone may have taken it while the queue was stopped: then they wait for the next one, and it stays theirs.
        if entry.identity and seats[entry.identity] and placesTaken() <= SLOTS then letIn(table.remove(line, i)) end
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
    -- The next turn first: an error in this one does not freeze the line.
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
    -- Nobody ahead: they get in at once, or learn their place. Behind others, the next turn tells them, in a second at most.
    if #line == 1 then turn() end
    if #line > 0 and not moving then
        moving = true
        SetTimeout(EVERY_MS, move)
    end
end)

AddEventHandler('playerJoining', function()
    entering[source] = nil
    local identity = GetPlayerIdentifierByType(source, 'macca')
    if identity then seats[identity] = nil end
end)

AddEventHandler('playerDropped', function(_, _, why)
    -- 5: their connection or their game went down. The others left for good.
    local identity = why == 5 and GetPlayerIdentifierByType(source, 'macca')
    if identity then seats[identity] = os.time() + Config.KeepSeconds end
end)

-- The queue restarts: those who wait knock at the door again, and find their place in line. The slot of those whose game is starting stays theirs.
AddEventHandler('onResourceStop', function(name)
    if name ~= GetCurrentResourceName() then return end
    for _, entry in ipairs(line) do keepTicket(entry) end
    for _, e in pairs(entering) do
        if e.entry.identity then seats[e.entry.identity] = e.since + GetConvarInt('network_arrivalSeconds', 180) end
    end
    SetResourceKvp('line', json.encode({ lastNumber = lastNumber, seats = seats, tickets = tickets }))
end)

-- 'queue' in the console: who waits, and since when.
RegisterCommand('queue', function()
    say('summary', placesTaken(), SLOTS, #line)
    for rank, entry in ipairs(line) do
        say('row', rank, entry.name, entry.priority, (GetGameTimer() - entry.since) // 60000)
    end
end, true)
