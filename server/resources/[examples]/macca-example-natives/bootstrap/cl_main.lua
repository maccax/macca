-- Authors : Macca
-- Date    : 2026-12-06
-- Desc    : start of the natives example

AddEventHandler('onClientResourceStart', function(resource)
    if resource ~= GetCurrentResourceName() then return end
    print('ready: "position" reads your position, your heading, your health and the time of the game through natives')
end)
