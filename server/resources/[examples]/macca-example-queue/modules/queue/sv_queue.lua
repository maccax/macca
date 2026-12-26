-- Authors : Macca
-- Date    : 2026-12-23
-- Desc    : the queue of a full server

-- The line moves every second, as long as somebody waits.
local EVERY_MS = 1000
-- A text is said again at least every minute: after five without news, the server would send the player away.
local AGAIN_MS = 60000
-- A game went down while it was loading: the launcher starts it again by itself, in a few seconds. Its slot waits that long.
local BACK_SECONDS = 20
-- A server that falls says nothing: what the queue needs is saved this often, as long as somebody is there.
local SAVE_MS = 30000
-- Back later than that, the server starts anew for everybody.
local RETURN_SECONDS = 600
-- The slots of the server (config_sv.cfg), at least one. Those who wait take none: network_maxWaiting says how many more may wait.
local SLOTS = math.max(1, GetConvarInt('network_maxPlayers', 64))

-- What the queue kept (see save), the time for the server, or for the queue alone, to come back: nobody loses their place. Written in the future, the clock went back: it says nothing.
local before = json.decode(GetResourceKvpString('line') or '{}')
local away = os.time() - (before.at or 0)
if away < 0 or away > RETURN_SECONDS then before = {} end

-- Those who wait, in the order they will get in; `number` is their ticket.
local line = {}
local lastNumber = before.lastNumber or 0
local moving = false
-- Those we let in who are not players yet: their game is starting, or another resource still holds them. [player] = { entry, since = when (os.time) }
local entering = {}
-- After a lost connection: the slots we keep, [identity] = until when (os.time); and the tickets, [identity] = { number, till }.
local seats, tickets = before.seats or {}, before.tickets or {}
-- The time the server took to come back does not count: their place waits KeepSeconds from now. Those who were playing keep their slot: they do not go behind those who were waiting.
local till = os.time() + Config.KeepSeconds
for _, ticket in pairs(tickets) do ticket.till = till end
for _, identity in ipairs(before.players or {}) do seats[identity] = till end
for identity, kept in pairs(seats) do seats[identity] = math.max(kept, till) end
-- Only the queue came back: they are still in the game.
for _, player in ipairs(GetPlayers()) do
    local identity = GetPlayerIdentifierByType(player, 'macca')
    if identity then seats[identity] = nil end
end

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

-- The players, and those who are getting in.
local function inside()
    settle()
    local count = GetNumPlayerIndices()
    for _ in pairs(entering) do count = count + 1 end
    return count
end

-- The slots taken: them, and the ones we keep.
local function placesTaken()
    local taken = inside()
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
        -- Their slot was waiting for them: they take it back before anyone else, as soon as there is room (somebody may have come in while the queue was stopped).
        if entry.identity and seats[entry.identity] and inside() < SLOTS then letIn(table.remove(line, i)) end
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
    -- 5: their connection or their game went down; 7: the server stops. The others left for good.
    local identity = (why == 5 or why == 7) and GetPlayerIdentifierByType(source, 'macca')
    if identity then seats[identity] = os.time() + Config.KeepSeconds end
end)

-- Everybody's place, on the disk: those who wait knock at the door again, and find theirs in line. The slot of those who play, or whose game is starting, stays theirs.
local function save()
    forget()
    -- Somebody we let in who never came: no slot for them after a restart.
    settle()
    local slots, waiting, players = {}, {}, {}
    for identity, kept in pairs(seats) do slots[identity] = kept end
    for _, e in pairs(entering) do
        if e.entry.identity then slots[e.entry.identity] = e.since + GetConvarInt('network_arrivalSeconds', 180) end
    end
    for identity, ticket in pairs(tickets) do waiting[identity] = ticket end
    for _, entry in ipairs(line) do
        if entry.identity then waiting[entry.identity] = { number = entry.number } end
    end
    for _, player in ipairs(GetPlayers()) do
        players[#players + 1] = GetPlayerIdentifierByType(player, 'macca')
    end
    SetResourceKvp('line', json.encode({ at = os.time(), lastNumber = lastNumber, seats = slots, tickets = waiting, players = players }))
end

AddEventHandler('onResourceStop', function(name)
    if name == GetCurrentResourceName() then save() end
end)

CreateThread(function()
    -- The first time, always: what was kept before the restart is over, even if they all came and left since.
    local busy = true
    while true do
        Wait(SAVE_MS)
        -- And once more after the last one is gone: their slot is free.
        local was = busy
        busy = #line > 0 or inside() > 0
        if busy or was then save() end
    end
end)

-- 'queue' in the console: who waits, and since when.
RegisterCommand('queue', function()
    say('summary', placesTaken(), SLOTS, #line)
    for rank, entry in ipairs(line) do
        say('row', rank, entry.name, entry.priority, (GetGameTimer() - entry.since) // 60000)
    end
end, true)
