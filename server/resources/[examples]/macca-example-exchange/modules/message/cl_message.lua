-- Authors : Macca
-- Date    : 2026-12-05
-- Desc    : envoyer un message au serveur, recevoir ceux des joueurs

RegisterCommand('say', function(_, args)
    local text = table.concat(args, ' ')
    if text == '' then
        print('say <texte>')
        return
    end
    TriggerServerEvent('macca-example-exchange:server:say', text)
end, false)

-- Sans RegisterNetEvent, un événement venu du serveur est refusé.
RegisterNetEvent('macca-example-exchange:client:message', function(author, text, time)
    print(('[%s] %s : %s'):format(time, author, text))
end)
