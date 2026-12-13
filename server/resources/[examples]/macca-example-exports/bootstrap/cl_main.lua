-- Authors : Macca
-- Date    : 2026-12-05
-- Desc    : démarrage de l'exemple des exports

AddEventHandler('onClientResourceStart', function(resource)
    if resource ~= GetCurrentResourceName() then return end
    print('prête : « count [n] » fait avancer le compteur de macca-example-counter')
end)
