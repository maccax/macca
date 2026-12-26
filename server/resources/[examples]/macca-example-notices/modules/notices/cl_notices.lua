-- Authors : Macca
-- Date    : 2026-12-25
-- Desc    : shows what the team says: an announcement to all, a warning to one, a planned restart

-- Macca carries the words and draws nothing. Change web/style.css for the look of your server, web/texts.js for its words, or write your own.

-- A restart said too late is wrong: "in 5 minutes", after waiting for its turn longer than this.
local STALE_MS = 20000

-- One at a time: what waits, what is on the screen, and since when.
local waiting, shown, since = {}, nil, 0
-- The key of a warning is held since then.
local held

local function push(notice)
    notice.at = GetGameTimer()
    waiting[#waiting + 1] = notice
end

-- kind: 'announce', or 'restart' with an empty text and the minutes left (15, 5 or 1).
AddEventHandler('serverAnnouncement', function(kind, text, minutes)
    push({ kind = kind, text = text, minutes = minutes })
end)

AddEventHandler('playerWarned', function(id, text)
    push({ kind = 'warning', id = id, text = text })
end)

-- The key of the card, as this player knows it: they may have changed it, and they may have a pad in hand.
local function theKey()
    local pad = not IsUsingKeyboardAndMouse()
    local label = GetKeyMappingKey('+readwarning', pad and 'pad_digitalbutton' or 'keyboard')
    return label, pad
end

local function show(notice)
    shown, since, held = notice, GetGameTimer(), nil
    local key, pad = theKey()
    SendNUIMessage({ action = 'show', kind = notice.kind, text = notice.text, minutes = notice.minutes, language = GetPlayerLanguage(), key = key, pad = pad })
end

local function close()
    shown, held = nil, nil
    SendNUIMessage({ action = 'close' })
end

local function hold(from)
    held = from
    local key, pad = theKey()
    SendNUIMessage({ action = 'hold', ms = from and Config.HoldMs or 0, key = key, pad = pad })
end

-- The team learns that the warning was read (the console says it).
local function read()
    ConfirmWarning(shown.id)
    close()
end

RegisterCommand('+readwarning', function()
    if shown and shown.kind == 'warning' then hold(GetGameTimer()) end
end, false)

RegisterCommand('-readwarning', function()
    if not (shown and held) then return end
    if GetGameTimer() - held >= Config.HoldMs then read() else hold(nil) end
end, false)

-- The player changes them in the settings of the game. The game has the key too: they keep driving.
RegisterKeyMapping('+readwarning', 'Close a warning (hold)', 'keyboard', 'RETURN')
RegisterKeyMapping('+readwarning', 'Close a warning (hold)', 'pad_digitalbutton', 'A')

-- The next one to show. A warning waits for the menu of the game to be closed: its key would choose a line there.
local function nextOne(now, menu)
    for i, notice in ipairs(waiting) do
        if notice.kind == 'restart' and now - notice.at > STALE_MS then
            table.remove(waiting, i)
            return nextOne(now, menu)
        end
        if notice.kind ~= 'warning' or not menu then return table.remove(waiting, i) end
    end
end

CreateThread(function()
    while true do
        local now, menu = GetGameTimer(), IsPauseMenuActive()
        if shown and shown.kind == 'warning' then
            if held and now - held >= Config.HoldMs then
                read()
            elseif menu then
                table.insert(waiting, 1, shown)
                close()
            end
        elseif shown and now - since >= Config.AnnouncementMs then
            close()
        end
        if not shown then
            local notice = nextOne(now, menu)
            if notice then show(notice) end
        end
        Wait(shown and 50 or 250)
    end
end)
