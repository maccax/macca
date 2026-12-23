-- Authors : Macca
-- Date    : 2026-12-23
-- Desc    : la caméra et l'interface : caméra libre, cacher l'affichage du jeu

State.hidden_hud = false
State.free_speed = 3

-- La racine de l'affichage du jeu : la cacher cache tout ce qu'elle contient.
local HUD = 0

-- ── La caméra libre ──────────────────────────────────────────────────────────

-- Elle part de ce qu'on voit. On la déplace et on la tourne comme on marche et on regarde ; sauter monte, s'accroupir descend, courir accélère.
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
            -- Le monde se charge autour d'elle, pas autour du joueur.
            SetFocusPosAndVel(at, vector3(0.0, 0.0, 0.0))
        end
    end)
end

-- Le sol sous la caméra ; passée sous la carte, elle le cherche d'en haut. Sans sol chargé, le joueur ne bouge pas.
local ABOVE = 300.0
local function come_here()
    local at = GetFinalRenderedCamCoord()
    local found, ground = GetGroundZAndNormalFor3dCoord(at)
    if not found then found, ground = GetGroundZAndNormalFor3dCoord(vector3(at.x, at.y, at.z + ABOVE)) end
    if not found then return 'Aucun sol par ici : approchez la caméra du sol.' end
    stop_camera()
    SetEntityCoords(PlayerPedId(), at.x, at.y, ground)
    return 'Vous y êtes.'
end

Levels.camera = function()
    local speeds = {}
    for i, metres in ipairs(METRES) do speeds[i] = { label = ('%d m/s'):format(metres) } end
    return {
        title = 'Caméra et interface',
        items = {
            {
                type = 'checkbox',
                label = 'Caméra libre',
                description = 'Elle se déplace comme vous marchez et regardez : sauter monte, s’accroupir descend, courir accélère. Votre personnage attend.',
                value = camera ~= nil,
                change = function(enabled)
                    if enabled then start_camera() else stop_camera() end
                    return enabled and 'La caméra est à vous.' or 'De retour derrière votre personnage.'
                end,
            },
            {
                type = 'list',
                label = 'Sa vitesse',
                options = speeds,
                value = State.free_speed,
                change = function(choice) State.free_speed = math.max(1, math.min(#METRES, math.floor(tonumber(choice) or 1))) end,
            },
            { label = 'M’amener ici', description = 'Votre personnage rejoint la caméra, au sol.', disabled = camera == nil, action = come_here },
            { type = 'separator', label = 'Interface' },
            {
                type = 'checkbox',
                label = 'Cacher l’affichage du jeu',
                description = 'La mini-carte, les étoiles, l’argent, les messages : une image propre.',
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
