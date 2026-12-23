-- Authors : Macca
-- Date    : 2026-12-05
-- Desc    : start of the exchange example, on the client

AddEventHandler('onClientResourceStart', function(resource)
    if resource ~= GetCurrentResourceName() then return end
    print('ready: "say <text>" sends the text to the server, which gives it to every player')
end)
