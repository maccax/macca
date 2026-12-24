-- Authors : Macca
-- Date    : 2026-12-15
-- Desc    : spawns the player, like a spawn manager: a point of the settings (or the one a resource asks for), the ground loaded,
--           the chosen character, then the event playerSpawned

-- nil: follow the convar spawn_auto, read on arrival (the convars of the server have come).
local autoSpawn = nil
local points = {}
for _, p in ipairs(Config.SpawnPoints) do points[#points + 1] = p end
local spawning = false

-- The ground under the point, loaded or at the end of the wait.
local function waitGround(position)
    local deadline = GetGameTimer() + Config.GroundWaitMs
    while not HasCollisionLoadedAroundPosition(position) and GetGameTimer() < deadline do
        RequestCollisionAtCoord(position)
        Wait(0)
    end
end

-- The player takes a character of this model, created at the point; the old one is put away.
local function takeModel(model, position, heading)
    local hash = type(model) == 'number' and model or GetHashKey(model)
    local old = PlayerPedId()
    if GetEntityModel(old) == hash then return old end
    local ped = CreatePed(4, hash, position.x, position.y, position.z, heading, false, false)
    if ped == 0 then
        print(T('macca-spawn: the character %s could not be made'):format(tostring(model)))
        return old
    end
    SetPedOutfit(ped)
    if not ChangePlayerPed(0, ped, false, false) then
        print(T('macca-spawn: the character %s cannot be taken'):format(tostring(model)))
        DeleteEntity(ped)
        return old
    end
    DeleteEntity(old)
    return ped
end

-- Spawns the player: spawn = { x, y, z, heading, model } (a point is drawn without it); cb(spawn) afterwards.
local function spawnPlayer(spawn, cb)
    if spawning then return false end
    spawn = spawn or points[math.random(#points)]
    if not spawn then return false end
    spawning = true
    CreateThread(function()
        local position = vector3(spawn.x, spawn.y, spawn.z)
        local heading = spawn.heading or 0.0
        local ped = PlayerPedId()
        FreezeEntityPosition(ped, true)
        waitGround(position)
        local model = spawn.model or Config.Model
        if model then ped = takeModel(model, position, heading) end
        local function place()
            ped = PlayerPedId()
            SetEntityCoordsNoOffset(ped, position, false, false, false, 0.0)
            SetEntityHeading(ped, heading)
        end
        FreezeEntityPosition(ped, true)
        place()
        FreezeEntityPosition(ped, false)
        local at = GetEntityCoords(PlayerPedId())
        print(T('macca-spawn: spawned at %.1f, %.1f, %.1f (read again: %.1f, %.1f, %.1f)'):format(spawn.x, spawn.y, spawn.z, at.x, at.y, at.z))
        -- The game can bring the player back to where they were: sent to the point again during the first seconds.
        -- The camera stayed where the save left it: placed again every second until it follows.
        local camera_until, camera_at, recalled = GetGameTimer() + Config.CameraWaitMs, 0, 0
        local function camera_far()
            return #(GetGameplayCamCoord() - GetEntityCoords(PlayerPedId())) > 30.0
        end
        local until_ms, back = GetGameTimer() + Config.WatchMs, 0
        while GetGameTimer() < until_ms or (GetGameTimer() < camera_until and camera_far()) do
            Wait(250)
            if #(GetEntityCoords(PlayerPedId()) - position) > 20.0 then
                place()
                back = back + 1
            elseif GetGameTimer() >= camera_at and camera_far() then
                place()
                camera_at, recalled = GetGameTimer() + 1000, recalled + 1
            end
        end
        if back > 0 then print(T('macca-spawn: sent back to the point %d times'):format(back)) end
        if recalled > 0 then
            print(T('macca-spawn: placed again %d times for the camera (%s)'):format(recalled, camera_far() and T('still far away') or T('it follows')))
        end
        -- The start is over: the game lifts its black, and the loading screen closes (the server decides, not Macca).
        SetLoadingScreenDone()
        ShutdownLoadingScreen()
        spawning = false
        TriggerEvent('playerSpawned', spawn)
        if cb then cb(spawn) end
    end)
    return true
end

exports('spawnPlayer', spawnPlayer)
exports('setAutoSpawn', function(on) autoSpawn = on and true or false end)
exports('addSpawnPoint', function(p) points[#points + 1] = p; return #points end)
exports('removeSpawnPoint', function(index) return table.remove(points, index) ~= nil end)

-- The arrival: spawn alone, when no resource takes care of it.
CreateThread(function()
    while PlayerPedId() == 0 do Wait(100) end
    -- Gives the other resources time to turn the automatic spawn off.
    Wait(1000)
    if autoSpawn == nil then autoSpawn = GetConvar('spawn_auto', '0') == '1' end
    print(T('macca-spawn: automatic spawn: %s'):format(autoSpawn and T('yes') or T('no')))
    if autoSpawn then spawnPlayer() end
end)
