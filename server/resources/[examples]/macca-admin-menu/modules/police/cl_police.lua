-- Authors : Macca
-- Date    : 2026-12-23
-- Desc    : the police: your stars, and the most stars allowed on the whole server

local MOST = 6

State.never_wanted = false

Levels.police = function()
    local ped, most = PlayerPedId(), GetMaxWantedLevel()
    local items = {
        {
            type = 'slider',
            label = T('Your stars'),
            description = most > 0 and T('The wanted level, right away.') or T('The server does not let the police chase: raise its limit first, below.'),
            disabled = most <= 0 or State.never_wanted,
            min = 0,
            max = math.max(1, most),
            step = 1,
            value = GetPlayerWantedLevel(ped),
            change = function(value)
                local stars = math.floor(tonumber(value) or 0)
                if stars <= 0 then ClearPlayerWantedLevel(PlayerPedId()) else SetWantedLevelForPed(PlayerPedId(), stars) end
                Refresh(500)
                return stars <= 0 and T('The police forget you.') or T('%d star%s.'):format(stars, stars > 1 and 's' or '')
            end,
        },
        {
            type = 'checkbox',
            label = T('Never wanted'),
            description = T('The police no longer chase you, whatever you do.'),
            value = State.never_wanted,
            change = function(enabled)
                State.never_wanted = enabled == true
                SetDisablePlayerWantedLevel(PlayerPedId(), State.never_wanted)
                Keep('never_wanted', State.never_wanted and function(me) SetDisablePlayerWantedLevel(me, true) end or nil)
                return State.never_wanted and T('The police ignore you.') or T('The police can chase you again.')
            end,
        },
        { type = 'separator', label = T('The whole server') },
        {
            type = 'slider',
            label = T('Most stars'),
            description = T('For every player, until the server starts again. 0: the police chase nobody.'),
            min = 0,
            max = MOST,
            step = 1,
            value = math.max(0, math.min(MOST, most)),
            change = function(value)
                TriggerServerEvent('macca-admin-menu:world', 'stars', math.floor(tonumber(value) or 0))
                Refresh(700)
            end,
        },
    }
    return { title = T('Police'), items = items }
end
