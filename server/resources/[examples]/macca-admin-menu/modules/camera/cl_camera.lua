-- Authors : Macca
-- Date    : 2026-12-23
-- Desc    : the camera and the interface: free camera, hide the display of the game

State.hidden_hud = false
State.free_speed = 3

-- The root of the display of the game: hiding it hides everything inside.
local HUD = 0

-- ── The free camera ──────────────────────────────────────────────────────────

-- It starts from what you see. It moves and turns as you walk and look; jump goes up, crouch goes down, run goes faster.
local camera
local CUT = { 'input_move_lr', 'input_move_ud', 'input_look_lr', 'input_look_ud', 'input_sprint', 'input_jump', 'input_duck', 'input_attack', 'input_aim' }
local METRES, TURN = { 2, 5, 10, 25, 60, 150 }, 220.0

local function stop_camera()
    if not camera then return end
    local cam = camera
    camera = nil
    RenderScriptCams(false, true, 300, true, false)
    DestroyCam(cam)
    ClearFocus()
    FreezeEntityPosition(PlayerPedId(), false)
end

local function pressed(control) return IsDisabledControlPressed(0, control) end

local function start_camera()
    local at, turn = GetFinalRenderedCamCoord(), GetFinalRenderedCamRot(2)
    local cam = CreateCameraWithParams('DEFAULT_SCRIPTED_CAMERA', at, vector3(turn.x, 0.0, turn.z), GetFinalRenderedCamFov(), true, 2)
    camera = cam
    RenderScriptCams(true, true, 300, true, false)
    CreateThread(function()
        local pitch, heading = turn.x, turn.z
        while camera == cam do
            Wait(0)
            FreezeEntityPosition(PlayerPedId(), true)
            for _, control in ipairs(CUT) do DisableControlAction(0, control, false) end
            local dt = GetFrameTime()
            heading = heading - GetDisabledControlNormal(0, 'input_look_lr') * TURN * dt
            pitch = math.max(-89.0, math.min(89.0, pitch - GetDisabledControlNormal(0, 'input_look_ud') * TURN * dt))
            local yaw, tilt = math.rad(heading), math.rad(pitch)
            local ahead = vector3(-math.sin(yaw) * math.cos(tilt), math.cos(yaw) * math.cos(tilt), math.sin(tilt))
            local side = vector3(math.cos(yaw), math.sin(yaw), 0.0)
            local lift = (pressed('input_jump') and 1.0 or 0.0) - (pressed('input_duck') and 1.0 or 0.0)
            local pace = METRES[State.free_speed] * (pressed('input_sprint') and 4.0 or 1.0) * dt
            at = at + (side * GetDisabledControlNormal(0, 'input_move_lr') - ahead * GetDisabledControlNormal(0, 'input_move_ud') + vector3(0.0, 0.0, lift)) * pace
            SetCamCoord(cam, at)
            SetCamRot(cam, vector3(pitch, 0.0, heading), 2)
            -- The world loads around it, not around the player.
            SetFocusPosAndVel(at, vector3(0.0, 0.0, 0.0))
        end
    end)
end

-- The ground below the camera; under the map, it is looked for from above. Without a loaded ground, the player does not move.
local ABOVE = 300.0
local function come_here()
    local at = GetFinalRenderedCamCoord()
    local found, ground = GetGroundZAndNormalFor3dCoord(at)
    if not found then found, ground = GetGroundZAndNormalFor3dCoord(vector3(at.x, at.y, at.z + ABOVE)) end
    if not found then return T('No ground here: bring the camera closer to it.') end
    stop_camera()
    SetEntityCoords(PlayerPedId(), at.x, at.y, ground)
    return T('Here you are.')
end

Levels.camera = function()
    local speeds = {}
    for i, metres in ipairs(METRES) do speeds[i] = { label = ('%d m/s'):format(metres) } end
    return {
        title = T('Camera and interface'),
        items = {
            {
                type = 'checkbox',
                label = T('Free camera'),
                description = T('It moves the way you walk and look: jump goes up, crouch goes down, sprint goes faster. Your character waits.'),
                value = camera ~= nil,
                change = function(enabled)
                    if enabled then start_camera() else stop_camera() end
                    return enabled and T('The camera is yours.') or T('Back behind your character.')
                end,
            },
            {
                type = 'list',
                label = T('Its speed'),
                options = speeds,
                value = State.free_speed,
                change = function(choice) State.free_speed = math.max(1, math.min(#METRES, math.floor(tonumber(choice) or 1))) end,
            },
            { label = T('Bring me here'), description = T('Your character joins the camera, on the ground.'), disabled = camera == nil, action = come_here },
            { type = 'separator', label = T('Interface') },
            {
                type = 'checkbox',
                label = T('Hide the display of the game'),
                description = T('The minimap, the stars, the money, the messages: a clean picture.'),
                value = State.hidden_hud,
                change = function(enabled)
                    State.hidden_hud = enabled == true
                    SetHudComponentHidden(HUD, State.hidden_hud)
                end,
            },
        },
    }
end

AddEventHandler('onClientResourceStop', function(resource)
    if resource == GetCurrentResourceName() then stop_camera() end
end)
