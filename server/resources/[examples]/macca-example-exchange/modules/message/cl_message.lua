-- Authors : Macca
-- Date    : 2026-12-05
-- Desc    : sending a message to the server, receiving those of the players

RegisterCommand('say', function(_, args)
    local text = table.concat(args, ' ')
    if text == '' then
        print('say <text>')
        return
    end
    TriggerServerEvent('macca-example-exchange:server:say', text)
end, false)

-- Without RegisterNetEvent, an event that comes from the server is refused.
RegisterNetEvent('macca-example-exchange:client:message', function(author, text, time)
    print(('[%s] %s: %s'):format(time, author, text))
end)
