-- Authors : Macca
-- Date    : 2026-12-06
-- Desc    : une page web dans l'image du jeu : « page » la montre avec le clavier et la souris, la page répond au Lua

local shown = false
local count = 0

-- Montre ou cache la page ; montrée, elle prend le clavier et la souris (le pointeur se montre, le jeu attend).
local function show(enabled)
    shown = enabled
    if enabled then count = count + 1 end
    SendNUIMessage({ action = enabled and 'show' or 'hide', text = 'Bonjour depuis le Lua', count = count })
    SetNuiFocus(enabled, enabled)
end

-- La page appelle fetch('https://macca-example-page/hello') : la réponse lui revient par cb.
RegisterNUICallback('hello', function(data, cb)
    print(('la page dit : %s (message n° %s)'):format(tostring(data.text), tostring(data.n)))
    cb({ received = true, time = GetGameTimer() })
end)

-- Ce qu'on tape dans la page, envoyé par Entrée.
RegisterNUICallback('say', function(data, cb)
    print(('la page envoie : %s'):format(tostring(data.text)))
    cb('ok')
end)

-- Le bouton « Fermer » et la touche Échap : la page se cache et rend la main au jeu.
RegisterNUICallback('close', function(_, cb)
    show(false)
    cb('ok')
end)

RegisterCommand('page', function()
    show(not shown)
end, false)

AddEventHandler('onClientResourceStart', function(resource)
    if resource ~= GetCurrentResourceName() then return end
    print('prête : « page » montre la page web par-dessus l\'image du jeu, avec le clavier et la souris')
end)
