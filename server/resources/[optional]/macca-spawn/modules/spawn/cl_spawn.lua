-- Authors : Macca
-- Date    : 2026-12-15
-- Desc    : l'apparition du joueur, comme un gestionnaire d'apparition : un point de la configuration (ou celui qu'une
--           ressource demande), le sol chargé, le personnage voulu, puis l'événement playerSpawned

-- nil : suivre la convar spawn_auto, lue à l'arrivée (les convars du serveur sont arrivées).
local autoSpawn = nil
local points = {}
for _, p in ipairs(Config.SpawnPoints) do points[#points + 1] = p end
local spawning = false

-- Le sol sous le point, chargé ou au bout de l'attente.
local function waitGround(position)
    local deadline = GetGameTimer() + Config.GroundWaitMs
    while not HasCollisionLoadedAroundPosition(position) and GetGameTimer() < deadline do
        RequestCollisionAtCoord(position)
        Wait(0)
    end
end

-- Le joueur prend un personnage de ce modèle, créé au point ; l'ancien est rangé.
local function takeModel(model, position, heading)
    local hash = type(model) == 'number' and model or GetHashKey(model)
    local old = PlayerPedId()
    if GetEntityModel(old) == hash then return old end
    local ped = CreatePed(4, hash, position.x, position.y, position.z, heading, false, false)
    if ped == 0 then
        print(('macca-spawn : le personnage %s n’a pas pu être créé'):format(tostring(model)))
        return old
    end
    SetPedOutfit(ped)
    if not ChangePlayerPed(0, ped, false, false) then
        print(('macca-spawn : impossible de prendre le personnage %s'):format(tostring(model)))
        DeleteEntity(ped)
        return old
    end
    DeleteEntity(old)
    return ped
end

-- Fait apparaître le joueur : spawn = { x, y, z, heading, model } (un point tiré au hasard sans lui) ; cb(spawn) après.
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
        print(('macca-spawn : apparu à %.1f, %.1f, %.1f (relu : %.1f, %.1f, %.1f)'):format(spawn.x, spawn.y, spawn.z, at.x, at.y, at.z))
        -- Le jeu peut ramener le joueur à sa place d'avant : renvoyé au point pendant les premières secondes.
        -- La caméra restée là où la partie l'a laissée : replacé chaque seconde jusqu'à ce qu'elle suive.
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
        if back > 0 then print(('macca-spawn : renvoyé %d fois au point'):format(back)) end
        if recalled > 0 then
            print(('macca-spawn : replacé %d fois pour la caméra (%s)'):format(recalled, camera_far() and 'toujours loin' or 'elle suit'))
        end
        -- Le départ est fini : le jeu lève son noir, et l'écran de chargement se ferme (le serveur décide, pas Macca).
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

-- L'arrivée : apparaître tout seul, si aucune ressource ne s'en charge.
CreateThread(function()
    while PlayerPedId() == 0 do Wait(100) end
    -- Laisse aux autres ressources le temps de couper l'apparition automatique.
    Wait(1000)
    if autoSpawn == nil then autoSpawn = GetConvar('spawn_auto', '0') == '1' end
    print(('macca-spawn : apparition automatique %s'):format(autoSpawn and 'oui' or 'non'))
    if autoSpawn then spawnPlayer() end
end)
