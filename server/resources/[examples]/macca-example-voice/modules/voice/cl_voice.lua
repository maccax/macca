-- Authors : Macca
-- Date    : 2026-12-25
-- Desc    : a sign for the voice chat: the player talks, their radio, how far they are heard, a microphone that Windows refuses

-- Macca carries the voices and draws nothing. GetVoiceState and GetTalkingPlayers say all there is to know: change web/style.css for the look of your server, or write your own.

-- How far they are heard shows for this long after they change it; a refusal stays readable, even after a short press.
local REACH_MS, REFUSAL_MS = 1800, 4000

local shown, shownMetres
local reach, reachUntil, refusal, refusalUntil = nil, 0, nil, 0

-- How loud the player is, from 0 to 1.
local function myLevel()
    local me = GetPlayerServerId(PlayerId())
    for _, voice in ipairs(GetTalkingPlayers()) do
        if voice.serverId == me then return voice.level end
    end
    return 0.0
end

-- What to show now: 'speaking', 'radio', the name of the reach that has just changed, 'forbidden', 'missing', or nothing.
local function sign(state, now)
    if reach and state.reach ~= reach then reachUntil = now + REACH_MS end
    reach = state.reach
    if state.open then
        if state.microphone == 'forbidden' or state.microphone == 'missing' then
            refusal, refusalUntil = state.microphone, now + REFUSAL_MS
            return refusal
        end
        refusalUntil = 0
        return state.radio and 'radio' or 'speaking'
    end
    if now < refusalUntil then return refusal end
    if now < reachUntil then return state.reach end
end

CreateThread(function()
    while true do
        -- nil: this server has no voice chat, or the player turned it off in the launcher.
        local state = GetVoiceState()
        local kind = state and sign(state, GetGameTimer())
        local metres = state and math.floor(state.metres + 0.5)
        if kind ~= shown or (kind and metres ~= shownMetres) then
            shown, shownMetres = kind, metres
            SendNUIMessage(kind and { action = 'show', kind = kind, metres = metres, language = GetPlayerLanguage() } or { action = 'hide' })
        end
        if kind == 'speaking' or kind == 'radio' then SendNUIMessage({ action = 'level', level = myLevel() }) end
        Wait(not state and 2000 or state.open and 70 or 150)
    end
end)
