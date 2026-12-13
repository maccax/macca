-- L'essai du réseau, côté client : il se présente, vérifie que ce qu'il reçoit arrive tout, une fois, dans l'ordre, et
-- envoie ce que le serveur lui demande.

local attendu, flots = 1, 0

print('couleur', GetConvar('networkTest_color', 'absente'))

RegisterNetEvent('essai-reseau:feu', function() print('feu', GlobalState.feu) end)

RegisterNetEvent('essai-reseau:reponse', function(texte) print('réponse', texte, GlobalState.feu) end)

RegisterNetEvent('essai-reseau:numero', function(n, total)
    if n ~= attendu then print('désordre', n, attendu) end
    attendu = n + 1
    if n == total then
        print('reçu', total)
        attendu = 1
    end
end)

RegisterNetEvent('essai-reseau:envoyer', function(total)
    for n = 1, total do TriggerServerEvent('essai-reseau:numero', n, total) end
end)

RegisterNetEvent('essai-reseau:flot', function() flots = flots + 1 end)

RegisterCommand('couleur', function() print('couleur', GetConvar('networkTest_color', 'absente')) end)
RegisterCommand('flots', function() print('flots', flots) end)

CreateThread(function()
    TriggerServerEvent('essai-reseau:bonjour', 'salut')
end)
