-- Authors : Macca
-- Date    : 2026-12-23
-- Desc    : la police : vos étoiles, et le plus d'étoiles permis à tout le serveur

local MOST = 6

State.never_wanted = false

Levels.police = function()
    local ped, most = PlayerPedId(), GetMaxWantedLevel()
    local items = {
        {
            type = 'slider',
            label = 'Vos étoiles',
            description = most > 0 and 'Le niveau de recherche, tout de suite.' or 'Le serveur ne laisse pas la police poursuivre : montez d’abord son plafond, plus bas.',
            disabled = most <= 0 or State.never_wanted,
            min = 0,
            max = math.max(1, most),
            step = 1,
            value = GetPlayerWantedLevel(ped),
            change = function(value)
                local stars = math.floor(tonumber(value) or 0)
                if stars <= 0 then ClearPlayerWantedLevel(PlayerPedId()) else SetWantedLevelForPed(PlayerPedId(), stars) end
                Refresh(500)
                return stars <= 0 and 'La police vous oublie.' or ('%d étoile%s.'):format(stars, stars > 1 and 's' or '')
            end,
        },
        {
            type = 'checkbox',
            label = 'Jamais recherché',
            description = 'La police ne vous poursuit plus, quoi que vous fassiez.',
            value = State.never_wanted,
            change = function(enabled)
                State.never_wanted = enabled == true
                SetDisablePlayerWantedLevel(PlayerPedId(), State.never_wanted)
                Keep('never_wanted', State.never_wanted and function(me) SetDisablePlayerWantedLevel(me, true) end or nil)
                return State.never_wanted and 'La police vous ignore.' or 'La police peut de nouveau vous poursuivre.'
            end,
        },
        { type = 'separator', label = 'Tout le serveur' },
        {
            type = 'slider',
            label = 'Étoiles au plus',
            description = 'Pour tous les joueurs, jusqu’au prochain lancement du serveur. 0 : la police ne poursuit personne.',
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
    return { title = 'Police', items = items }
end
