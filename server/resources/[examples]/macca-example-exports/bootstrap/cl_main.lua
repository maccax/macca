-- Authors : Macca
-- Date    : 2026-12-05
-- Desc    : start of the exports example

AddEventHandler('onClientResourceStart', function(resource)
    if resource ~= GetCurrentResourceName() then return end
    print('ready: "count [n]" moves the counter of macca-example-counter forward')
end)
