-- Authors : Macca
-- Date    : 2026-12-05
-- Desc    : appeler les exports d'une autre ressource, lui donner une fonction à rappeler

local COUNTER = 'macca-example-counter'
local notified = false

RegisterCommand('count', function(_, args)
    -- Pas de dépendance dans le manifeste (convention de Macca) : on regarde si l'autre ressource tourne.
    if GetResourceState(COUNTER) ~= 'started' then
        print(COUNTER .. ' ne tourne pas : start ' .. COUNTER)
        return
    end
    if not notified then
        notified = true
        exports[COUNTER]:whenReached(10, function(total)
            print(('le compteur a atteint 10 (il vaut %d)'):format(total))
        end)
    end
    local total = exports[COUNTER]:add(tonumber(args[1]))
    print(('compteur : %d'):format(total))
end, false)

-- Le compteur redémarre à zéro : notre demande de rappel est partie avec lui.
AddEventHandler('onClientResourceStop', function(resource)
    if resource == COUNTER then notified = false end
end)
