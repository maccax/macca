-- Authors : Macca
-- Date    : 2026-12-05
-- Desc    : start of the loops example

AddEventHandler('onClientResourceStart', function(resource)
    if resource ~= GetCurrentResourceName() then return end
    print('ready: "frames" counts the frames, "density 0.1" sets the population, "density off" gives it back')
end)
