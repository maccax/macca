-- Authors : Macca
-- Date    : 2026-12-06
-- Desc    : a web page over the game: 'page' shows it with the keyboard and the mouse, and the page answers the Lua

local shown = false
local count = 0

-- Shows or hides the page. Shown, it takes the keyboard and the mouse (the pointer shows, the game waits).
local function show(enabled)
    shown = enabled
    if enabled then count = count + 1 end
    SendNUIMessage({ action = enabled and 'show' or 'hide', text = 'Hello from the Lua', count = count })
    SetNuiFocus(enabled, enabled)
end

-- The page calls fetch('https://macca-example-page/hello'): the answer goes back through cb.
RegisterNUICallback('hello', function(data, cb)
    print(('the page says: %s (message %s)'):format(tostring(data.text), tostring(data.n)))
    cb({ received = true, time = GetGameTimer() })
end)

-- What is typed in the page, sent with Enter.
RegisterNUICallback('say', function(data, cb)
    print(('the page sends: %s'):format(tostring(data.text)))
    cb('ok')
end)

-- The Close button and the Escape key: the page hides and gives the controls back to the game.
RegisterNUICallback('close', function(_, cb)
    show(false)
    cb('ok')
end)

RegisterCommand('page', function()
    show(not shown)
end, false)

AddEventHandler('onClientResourceStart', function(resource)
    if resource ~= GetCurrentResourceName() then return end
    print('ready: "page" shows the web page over the game, with the keyboard and the mouse')
end)
