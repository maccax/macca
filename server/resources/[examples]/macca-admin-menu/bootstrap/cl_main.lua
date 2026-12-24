-- Authors : Macca
-- Date    : 2026-12-06
-- Desc    : the admin menu, a list: the stack of its levels, and what the player does

-- The levels of the menu, by name: function(argument) -> { title, subtitle, items }. An item:
--   type        'button' (default), 'checkbox', 'list', 'slider' or 'separator'
--   label, description, trailing (a text on the right of a button), disabled, swatch (a colour, '#rrggbb')
--   value       checkbox: a boolean; list: the rank, from 1; slider: the value
--   options     list: { { label = '…' }, … }; min, max, step: slider
--   submenu     the level this button opens: 'name' or 'name:argument'
--   action      function(value) -> message, when it is chosen (Enter)
--   change      function(value) -> message, when it changes (checkbox, list, slider)
--   favorite    the key of this line among the favorites ('vehicle:<hash>'): F adds it or takes it out (Favorites)
--   keywords    more words for the search (Tab): the technical name of a model
-- The message shows below the menu; an error is caught and told.
Levels = {}
-- What the modules keep (switches, the weather chosen).
State = {}
-- The saved places, kept by the server: a table per slot, or false.
Places = {}

-- The sections of the first level, in this order. One without a level does not show, nor one whose right the server does not give (`right`).
local rights = {}
local SECTIONS = {
    { id = 'player', label = T('Player'), description = T('Your health, and what can harm you.') },
    { id = 'ped', label = T('Character'), description = T('Become someone else, your clothes, your body.') },
    { id = 'weapons', label = T('Weapons'), description = T('Any weapon, by category; the ammo.') },
    { id = 'vehicles', label = T('Vehicles'), description = T('Spawn one, and everything about your car.') },
    { id = 'people', label = T('People'), description = T('Bring in allies, enemies, bodyguards.') },
    { id = 'world', label = T('World'), description = T('The time, the weather, the population.') },
    { id = 'police', label = T('Police'), description = T('The wanted level.') },
    { id = 'teleport', label = T('Teleport'), description = T('Move at once, and find your places again.') },
    { id = 'camera', label = T('Camera and interface'), description = T('Free camera, hide the interface.') },
    { id = 'players', label = T('Players'), description = T('Those of the server: join them, help them, kick them.') },
    { id = 'resources', label = T('Resources'), description = T('Those of the server: start, stop and restart them.'), right = 'resources' },
    { id = 'developer', label = T('Developer'), description = T('Your position, what you look at, the scripts of the game.') },
}

-- The models of the game (GetModelCatalog), read once per kind: 'vehicles', 'peds', 'weapons'.
local catalogs = {}
function Catalog(kind)
    catalogs[kind] = catalogs[kind] or GetModelCatalog(kind)
    return catalogs[kind]
end

-- Favorites and recent ones kept under old names: read once, and kept under the new ones.
local OLD_KINDS = { vehicule = 'vehicle', arme = 'weapon', personnage = 'ped' }
local function migrate_old_kvp()
    local old, h = {}, StartFindKvp('favori:')
    local k = FindKvp(h)
    while k do
        old[#old + 1] = k
        k = FindKvp(h)
    end
    EndFindKvp(h)
    for _, key in ipairs(old) do
        local kind, rest = key:sub(#'favori:' + 1):match('^([^:]+):(.*)$')
        if kind and OLD_KINDS[kind] then SetResourceKvp('favorite:' .. OLD_KINDS[kind] .. ':' .. rest, '1') end
        DeleteResourceKvp(key)
    end
    for old_kind, kind in pairs(OLD_KINDS) do
        local v = GetResourceKvpString('recents:' .. old_kind)
        if v then
            if not GetResourceKvpString('recents:' .. kind) then SetResourceKvp('recents:' .. kind, v) end
            DeleteResourceKvp('recents:' .. old_kind)
        end
    end
end
migrate_old_kvp()

-- The favorites (F): a key per line ('vehicle:<hash>'), kept from one game to the next (SetResourceKvp),
-- read once into memory (a list of 2,714 characters does not make 2,714 reads).
Favorites = {}
local favorites
local function favorites_map()
    if favorites then return favorites end
    favorites = {}
    local p = StartFindKvp('favorite:')
    local k = FindKvp(p)
    while k do
        favorites[k:sub(#'favorite:' + 1)] = true
        k = FindKvp(p)
    end
    EndFindKvp(p)
    return favorites
end
function Favorites.has(key) return key ~= nil and favorites_map()[key] == true end
function Favorites.set(key, enabled)
    favorites_map()[key] = enabled or nil
    if enabled then SetResourceKvp('favorite:' .. key, '1') else DeleteResourceKvp('favorite:' .. key) end
end
-- The keys of the favorites that start with `prefix` ('vehicle:').
function Favorites.list(prefix)
    local keys = {}
    for key in pairs(favorites_map()) do
        if key:sub(1, #prefix) == prefix then keys[#keys + 1] = key end
    end
    return keys
end

-- The last ones chosen of a kind ('vehicle'), the latest first, kept from one game to the next.
Recents = { MAX = 12 }
function Recents.list(kind)
    local t = {}
    for v in (GetResourceKvpString('recents:' .. kind) or ''):gmatch('[^,]+') do t[#t + 1] = v end
    return t
end
function Recents.add(kind, value)
    local t = { tostring(value) }
    for _, v in ipairs(Recents.list(kind)) do
        if v ~= tostring(value) and #t < Recents.MAX then t[#t + 1] = v end
    end
    SetResourceKvp('recents:' .. kind, table.concat(t, ','))
end

Levels.root = function()
    local items = {}
    for _, s in ipairs(SECTIONS) do
        if Levels[s.id] and (not s.right or rights[s.right]) then items[#items + 1] = { label = s.label, description = s.description, submenu = s.id } end
    end
    return { title = T('Admin menu'), subtitle = 'Macca Games', items = items }
end

-- What a ticked box holds, by name: set again every second, because the game sometimes gives the player another ped. Without a function, nothing holds any more.
local kept, keeping = {}, false
function Keep(name, apply)
    kept[name] = apply
    if apply then apply(PlayerPedId()) end
    if keeping or not next(kept) then return end
    keeping = true
    CreateThread(function()
        while next(kept) do
            Wait(1000)
            local ped = PlayerPedId()
            for _, again in pairs(kept) do again(ped) end
        end
        keeping = false
    end)
end

local is_open, mouse, searching = false, false, false
-- The stack: the names of the open levels, from the first to the one on screen; and that level, built (its functions).
local stack = {}
local current = nil

-- The level `id` ('name' or 'name:argument'), built by its module.
local function build_level(id)
    local name, argument = id:match('^([^:]+):?(.*)$')
    local level = Levels[name] and Levels[name](argument ~= '' and argument or nil)
    return level or { title = id, items = {} }
end

-- Sends the page everything: the stack, and the level on screen without its functions.
local function send_state()
    local id = stack[#stack]
    current = build_level(id)
    local items = {}
    for i, item in ipairs(current.items) do
        items[i] = {
            index = i,
            type = item.type or 'button',
            label = item.label,
            description = item.description,
            trailing = item.trailing,
            disabled = item.disabled == true,
            swatch = item.swatch,
            submenu = item.submenu ~= nil,
            value = item.value,
            options = item.options,
            min = item.min,
            max = item.max,
            step = item.step,
            favorite = item.favorite and Favorites.has(item.favorite) or nil,
            keywords = item.keywords,
        }
        -- A line that can be a favorite says so even when it is not: the page then offers F.
        if item.favorite and items[i].favorite == nil then items[i].favorite = false end
    end
    SendNUIMessage({
        action = 'state',
        stack = stack,
        level = { id = id, title = current.title, subtitle = current.subtitle, items = items },
    })
end

local function notify(text, failed)
    if text then
        SendNUIMessage({ action = 'result', text = tostring(text), failed = failed == true })
    end
end

-- The result of an action that ends later (something created, in a thread): the same note as an action. The level follows.
function Announce(text, failed)
    notify(text, failed)
    if is_open then send_state() end
end

-- The level on screen, read again in a moment: a door takes a second to open, a paint a frame to show.
function Refresh(ms)
    SetTimeout(ms or 0, function() if is_open then send_state() end end)
end

-- While the menu is open the game keeps its input: you walk, drive and look around. The keys of the menu (arrows, Enter, Backspace, Tab, F, Esc, F6, Alt)
-- stay with the page. The search (Tab) and the mouse (Alt) take the whole keyboard: the letters you type do not make the character walk.
local function sync_inputs()
    SetNuiFocusKeepInput(is_open and not mouse and not searching)
end

-- With a gamepad the game gets the buttons too. Those of the menu work for it only while it is open: no phone, no radio, no change of character.
local PAD_CONTROLS = {
    'input_frontend_nav_up', 'input_frontend_nav_down', 'input_frontend_nav_left', 'input_frontend_nav_right',
    'input_frontend_accept', 'input_frontend_cancel', 'input_frontend_y',
}
-- In a car three actions still go through: D-pad right (the choice of the character), D-pad left held (the radio) and Y (get out).
local ALSO_CUT = {
    'input_character_wheel', 'input_show_switch_character', 'input_switch_character', 'input_veh_exit', 'input_enter',
    'input_veh_next_radio', 'input_veh_prev_radio', 'input_veh_next_radio_track', 'input_veh_prev_radio_track',
}
local pad = false
local function keep_buttons()
    CreateThread(function()
        while is_open and pad do
            for _, control in ipairs(PAD_CONTROLS) do SetInputExclusive(2, control) end
            for _, control in ipairs(ALSO_CUT) do DisableControlAction(0, control, true) end
            Wait(0)
        end
    end)
end

local worded = false
local function set_open(enabled)
    is_open = enabled
    if enabled and pad then keep_buttons() end
    if enabled then
        stack, mouse, searching = { 'root' }, false, false
        if not worded then worded = true SendNUIMessage({ action = 'words', words = Words() }) end
        if pad then SendNUIMessage({ action = 'pad' }) end
        send_state()
    else
        stack, current = {}, nil
        SendNUIMessage({ action = 'close' })
    end
    -- Open, the menu takes the keyboard (arrows, Enter, Backspace); Alt gives it the mouse too.
    SetNuiFocus(enabled, false)
    sync_inputs()
end

-- F6 asks the server, the only judge of the right (Config.right, bootstrap/sv_main.lua); the menu opens on its yes only. Closing asks
-- nothing. A question left without an answer (the server restarts) can be asked again 5 seconds later.
local requested_at = nil

local function toggle()
    if is_open then
        set_open(false)
    elseif not requested_at or GetGameTimer() - requested_at > 5000 then
        requested_at = GetGameTimer()
        TriggerServerEvent('macca-admin-menu:open')
    end
end

RegisterCommand('adminmenu', function()
    pad = false
    toggle()
end, false)
RegisterKeyMapping('adminmenu', T('Open or close the admin menu'), 'keyboard', Config.key)

-- With a gamepad, two buttons: each of them, alone, is already used by the game, on foot or in a car.
local holding = false
RegisterCommand('+adminmenu_hold', function() holding = true end, false)
RegisterCommand('-adminmenu_hold', function() holding = false end, false)
RegisterCommand('+adminmenu_pad', function()
    if not holding then return end
    pad = true
    toggle()
end, false)
RegisterCommand('-adminmenu_pad', function() end, false)
RegisterKeyMapping('+adminmenu_hold', T('Admin menu on a gamepad: hold'), 'pad_digitalbutton', Config.pad_hold)
RegisterKeyMapping('+adminmenu_pad', T('Admin menu on a gamepad: then press'), 'pad_digitalbutton', Config.pad_open)

RegisterNetEvent('macca-admin-menu:open', function(allowed, given)
    requested_at, rights = nil, given or {}
    if allowed ~= true then
        print(T('admin menu: refused by the server (right %s)'):format(Config.right))
        UiFeedPostToast(T('Admin menu'), T('Only for those who have the right %s: the owner of the server gives it.'):format(Config.right), 6)
        return
    end
    if not is_open then
        set_open(true)
        -- The saved places, up to date (they only go to the players who have the right).
        TriggerServerEvent('macca-admin-menu:places:request')
    end
end)

RegisterNUICallback('close', function(_, cb)
    set_open(false)
    cb('ok')
end)

-- The page says whether the last input came from the gamepad.
RegisterNUICallback('pad', function(data, cb)
    local active = type(data) == 'table' and data.active == true
    if active and not pad and is_open then
        pad = true
        keep_buttons()
    end
    pad = active
    cb('ok')
end)

RegisterNUICallback('mouse', function(_, cb)
    if is_open then
        mouse = not mouse
        SetNuiFocus(true, mouse)
        sync_inputs()
        SendNUIMessage({ action = 'mouse', active = mouse })
    end
    cb('ok')
end)

-- The page says when its search opens or closes.
RegisterNUICallback('search', function(data, cb)
    searching = type(data) == 'table' and data.active == true
    if is_open then sync_inputs() end
    cb('ok')
end)

-- What the player does in the page: choose, change, go back. It is ignored when its level is no longer on screen.
RegisterNUICallback('gesture', function(data, cb)
    cb('ok')
    if not is_open or not current or type(data) ~= 'table' or data.level ~= stack[#stack] then return end
    if data.action == 'back' then
        if #stack > 1 then
            table.remove(stack)
            send_state()
        end
        return
    end
    local item = current.items[tonumber(data.index) or 0]
    -- F: the line joins the favorites, or leaves them; the level is built again (a list of favorites too).
    if data.action == 'favorite' then
        if item and item.favorite then
            Favorites.set(item.favorite, data.value == true)
            send_state()
        end
        return
    end
    if not item or item.disabled then return end
    if data.action == 'select' and item.submenu then
        stack[#stack + 1] = item.submenu
        send_state()
        return
    end
    local handler = (data.action == 'change' and item.change) or item.action or item.change
    if type(handler) ~= 'function' then return end
    local ok, message = pcall(handler, data.value)
    if not ok then
        print(T('error in "%s": %s'):format(tostring(item.label), tostring(message)))
        notify(T('Failed: the details are in the F8 console.'), true)
    else
        notify(message)
    end
    -- The level is built again: its values and its texts follow the action.
    send_state()
end)

-- The server sends the saved places (at the start, then at each change).
RegisterNetEvent('macca-admin-menu:places', function(places)
    Places = type(places) == 'table' and places or {}
    if is_open then send_state() end
end)

AddEventHandler('onClientResourceStart', function(resource)
    if resource ~= GetCurrentResourceName() then return end
    TriggerServerEvent('macca-admin-menu:places:request')
    print(T('ready: %s opens the admin menu'):format(Config.key))
end)

-- Stopped with the menu open, the resource gives the input back to the game.
AddEventHandler('onClientResourceStop', function(resource)
    if resource == GetCurrentResourceName() and is_open then
        SetNuiFocusKeepInput(false)
        SetNuiFocus(false, false)
    end
end)
