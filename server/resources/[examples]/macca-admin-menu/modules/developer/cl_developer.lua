-- Authors : Macca
-- Date    : 2026-12-23
-- Desc    : for developers: your position, what you look at, and the scripts of the game to turn off

State.coordinates = false
State.looking = false
State.scripts = {}

-- The scripts of the game that can be turned off without breaking it (SetGameScriptEnabled).
local SCRIPTS = {
    { program = 'acthub', label = T('Activity sign-ups'), description = T('The people, the prompts and the vehicles of the activity places.') },
    { program = 'worldshops', label = T('Shops'), description = T('The prompts and the greeting of the shops; the seller and the music stay.') },
    { program = 0x9EDAAB12, label = T('Timed challenges'), description = T('The challenges the game starts in town.') },
}
local KINDS = { T('character'), T('vehicle'), T('object') }
local EVERYTHING, FAR = -1, 60.0

local function round(n) return ('%.2f'):format(n) end

-- What the camera looks at, up to sixty metres away.
local function seen()
    local from, turn = GetFinalRenderedCamCoord(), GetFinalRenderedCamRot(2)
    local yaw, tilt = math.rad(turn.z), math.rad(turn.x)
    local ahead = vector3(-math.sin(yaw) * math.cos(tilt), math.cos(yaw) * math.cos(tilt), math.sin(tilt))
    local ray = StartExpensiveSynchronousShapeTestLosProbe(from, from + ahead * FAR, EVERYTHING, PlayerPedId(), 7)
    local _, hit, point, _, entity = GetShapeTestResult(ray, false)
    if hit ~= 1 then return { T('Nothing within 60 m') } end
    if entity == 0 then return { T('The scenery'), ('%s, %s, %s'):format(round(point.x), round(point.y), round(point.z)) } end
    local at = GetEntityCoords(entity)
    return {
        ('%s %d'):format(KINDS[GetEntityType(entity)] or T('entity'), entity),
        T('model 0x%08X'):format(GetEntityModel(entity) % 4294967296),
        T('network %s · player %s'):format(NetworkGetEntityIsNetworked(entity) and NetworkGetNetworkIdFromEntity(entity) or T('no'), NetworkGetEntityOwner(entity)),
        ('%s, %s, %s · %s°'):format(round(at.x), round(at.y), round(at.z), round(GetEntityHeading(entity))),
    }
end

-- A panel in a corner of the screen, read again four times a second while one of the two boxes is ticked.
local running = false
local function sheet()
    if running then return end
    running = true
    CreateThread(function()
        while State.coordinates or State.looking do
            local blocks = {}
            if State.coordinates then
                local ped = PlayerPedId()
                local at = GetEntityCoords(ped)
                blocks[#blocks + 1] = { title = T('You'), lines = { ('%s, %s, %s'):format(round(at.x), round(at.y), round(at.z)), T('heading %s°'):format(round(GetEntityHeading(ped))) } }
            end
            if State.looking then blocks[#blocks + 1] = { title = T('What you look at'), lines = seen() } end
            SendNUIMessage({ action = 'sheet', blocks = blocks })
            Wait(250)
        end
        SendNUIMessage({ action = 'sheet', blocks = {} })
        running = false
    end)
end

Levels.developer = function()
    local items = {
        {
            type = 'checkbox',
            label = T('Your position'),
            description = T('On the right of the screen, live.'),
            value = State.coordinates,
            change = function(enabled) State.coordinates = enabled == true sheet() end,
        },
        {
            type = 'checkbox',
            label = T('What you look at'),
            description = T('Its model, its number, its place, and the player who simulates it.'),
            value = State.looking,
            change = function(enabled) State.looking = enabled == true sheet() end,
        },
        {
            label = T('Write my position'),
            description = T('In the F8 console, ready to paste into a script.'),
            action = function()
                local ped = PlayerPedId()
                local at = GetEntityCoords(ped)
                print(('vector4(%s, %s, %s, %s)'):format(round(at.x), round(at.y), round(at.z), round(GetEntityHeading(ped))))
                return T('Written in the F8 console.')
            end,
        },
        { type = 'separator', label = T('Scripts of the game') },
    }
    for _, script in ipairs(SCRIPTS) do
        items[#items + 1] = {
            type = 'checkbox',
            label = script.label,
            description = script.description .. T(' Unticked, the script no longer starts in your game.'),
            value = State.scripts[script.program] ~= false,
            change = function(enabled)
                State.scripts[script.program] = enabled == true
                SetGameScriptEnabled(script.program, enabled == true)
                return enabled and T('It will start again.') or T('Turned off in your game.')
            end,
        }
    end
    return { title = T('Developer'), items = items }
end
