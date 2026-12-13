-- Authors : Macca
-- Date    : 2026-12-06
-- Desc    : démarrage de l'exemple des natives

AddEventHandler('onClientResourceStart', function(resource)
    if resource ~= GetCurrentResourceName() then return end
    print('prête : « position » lit ta position, ton cap, ta santé et l\'heure du jeu par des natives')
end)
