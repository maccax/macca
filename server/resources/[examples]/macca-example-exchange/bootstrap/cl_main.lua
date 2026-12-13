-- Authors : Macca
-- Date    : 2026-12-05
-- Desc    : démarrage de l'exemple d'échange, côté client

AddEventHandler('onClientResourceStart', function(resource)
    if resource ~= GetCurrentResourceName() then return end
    print('prête : « say <texte> » envoie le texte au serveur, qui le rend à tous les joueurs')
end)
