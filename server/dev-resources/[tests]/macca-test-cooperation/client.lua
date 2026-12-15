RegisterCommand('essaiEtape', function() TriggerServerEvent('coop:valider') end)
RegisterCommand('essaiBilan', function() TriggerServerEvent('coop:bilan') end)
RegisterNetEvent('coop:etat', function(texte) print(texte) end)
RegisterNetEvent('coop:terminee', function() print('Objectif commun terminé') end)
