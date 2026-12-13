-- Authors : Macca
-- Date    : 2026-12-05
-- Desc    : démarrage de l'exemple des boucles

AddEventHandler('onClientResourceStart', function(resource)
    if resource ~= GetCurrentResourceName() then return end
    print('prête : « frames » compte les images, « density 0.1 » règle la population, « density off » la rend')
end)
