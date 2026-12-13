-- L'essai du réseau, côté serveur : il accueille les joueurs, leur répond, et vérifie que ce que chacun envoie arrive
-- tout, une fois, dans l'ordre. Les commandes de la console du serveur mènent l'essai.

local attendus = {}

AddEventHandler('playerJoining', function()
    print('arrive', source, GetPlayerName(source), GetPlayerIdentifierByType(source, 'ip'))
end)

AddEventHandler('playerDropped', function(raison)
    print('part', source, raison)
    attendus[source] = nil
end)

-- Le premier message d'un joueur : l'état global passe au rouge, un événement part, puis le vert. Le gestionnaire de
-- l'événement doit lire rouge ; la réponse, envoyée après le vert, lit vert.
RegisterNetEvent('essai-reseau:bonjour', function(texte)
    print('bonjour de', source, texte)
    GlobalState.feu = 'rouge'
    TriggerClientEvent('essai-reseau:feu', source)
    GlobalState.feu = 'vert'
    TriggerClientEvent('essai-reseau:reponse', source, texte:upper())
end)

-- Les numéros envoyés par un joueur : tous doivent arriver, une fois chacun, dans l'ordre.
RegisterNetEvent('essai-reseau:numero', function(n, total)
    local attendu = attendus[source] or 1
    if n ~= attendu then print('désordre de', source, n, attendu) end
    attendus[source] = n + 1
    if n == total then
        print('reçu de', source, total)
        attendus[source] = 1
    end
end)

-- rafale <nombre> [octets] : des numéros à tous les joueurs, d'un coup.
RegisterCommand('rafale', function(_, args)
    local total, charge = tonumber(args[1]) or 100, ('x'):rep(tonumber(args[2]) or 0)
    for n = 1, total do TriggerClientEvent('essai-reseau:numero', -1, n, total, charge) end
end)

-- demander <nombre> : chaque joueur envoie autant de numéros au serveur.
RegisterCommand('demander', function(_, args)
    TriggerClientEvent('essai-reseau:envoyer', -1, tonumber(args[1]) or 100)
end)

-- dehors <joueur> <raison> : renvoie un joueur.
RegisterCommand('dehors', function(_, args) DropPlayer(args[1], args[2] or 'dehors') end)

-- flot <par seconde> [octets] : une diffusion continue, numérotée ; flot 0 l'arrête.
local flot, numero = 0, 0
RegisterCommand('flot', function(_, args)
    local avant = flot
    flot = tonumber(args[1]) or 0
    local charge = ('x'):rep(tonumber(args[2]) or 0)
    if avant == 0 and flot > 0 then
        CreateThread(function()
            while flot > 0 do
                numero = numero + 1
                TriggerClientEvent('essai-reseau:flot', -1, numero, charge)
                Wait(math.max(1, math.floor(1000 / flot)))
            end
        end)
    end
end)
