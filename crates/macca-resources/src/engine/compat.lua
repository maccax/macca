-- Les fonctions que les scripts du jeu précédent appellent et que le jeu fait autrement : mêmes noms, mêmes arguments, mêmes unités. Côté client. Chargé
-- par une ressource au premier appel d'un de ces noms (`prelude.lua`) ; une native du jeu du même nom passe toujours devant.
-- Une page par fonction : docs/reference/functions.
local M = ...
local C = {}

-- Ce que cette version sait du jeu : des correspondances, des empreintes, la forme de ses blocs. Donné par l'hôte (`Host::compat_values`), une
-- ligne par valeur : la table, la clé, la valeur.
local KNOWN = { weather = {}, sound = {}, value = {}, block = {} }
for kind, key, value in M.values:gmatch('([^\t\n]+)\t([^\t\n]+)\t([^\n]+)') do
    if KNOWN[kind] then KNOWN[kind][key] = tonumber(value) or value end
end

-- Un bloc que le jeu lit, fait de champs nommés. Sa forme : la taille, puis « nom:genre:place » ; « =valeur » : toujours la même. Un champ absent vaut zéro.
local function block(name, given)
    local size, fields = (KNOWN.block[name] or error(name .. ': this host does not know its shape', 3)):match('^(%d+) (.+)$')
    local made, at = {}, 0
    for what, kind, place in fields:gmatch('(%S+):(%a%d?):(%d+)') do
        local value = what:sub(1, 1) == '=' and tonumber(what:sub(2)) or given and given[what]
        if value then
            made[#made + 1] = string.rep('\0', tonumber(place) - at) .. string.pack('<' .. kind, value)
            at = tonumber(place) + string.packsize('<' .. kind)
        end
    end
    return table.concat(made) .. string.rep('\0', tonumber(size) - at)
end

local function on(value) return value ~= nil and value ~= false and value ~= 0 end
local function hash(value) return bit32.band(type(value) == 'string' and GetHashKey(value) or value or 0, 0xffffffff) end
-- Une position en trois nombres ou en un vecteur, et ce qui suit.
local function place(x, y, z, ...)
    if type(x) ~= 'number' then return x, y, z, ... end
    return vector3(x, y, z), ...
end

-- ---------------------------------------------------------------------------------------------------------------
-- L'écran : fondus, rectangle, images, repères.

-- Une demande de noir par ressource, levée à son arrêt ; l'image revient quand plus personne n'en demande.
local FADE = math.max(bit32.band(GetHashKey('macca-fade-' .. GetCurrentResourceName()), 0x7fffffff), 1)
local faded = false

function C.DoScreenFadeOut(duration)
    if faded then return end
    faded = true
    M.inner(13693)(FADE, math.floor(duration or 0), 0, 0, 0, false, 0, 0)
end

function C.DoScreenFadeIn(duration)
    if not faded then return end
    faded = false
    M.inner(14169)(FADE, math.floor(duration or 0), 0)
end

AddEventHandler('onResourceStop', function(name)
    if name == GetCurrentResourceName() then C.DoScreenFadeIn(0) end
end)

-- À chaque image. x et y : le centre ; tout est en part de l'écran.
function C.DrawRect(x, y, width, height, r, g, b, a) DrawRectRt(-1, x, y, width, height, 0.0, r, g, b, a) end

-- ---------------------------------------------------------------------------------------------------------------
-- Les commandes : IsControlPressed et les autres prennent déjà les numéros du jeu précédent (prelude.lua).

function C.DisableAllControlActions() M.control_turn(nil, false) end
function C.IsControlEnabled(_, control) return not M.control_is_off(control) end
function C.SetControlNormal(group, control, value) return SetControlValueNextFrame(group, M.control_hash(control) or control, value) end
-- Le joueur se sert du clavier et de la souris, pas de la manette. IsInputDisabled : l'ancien nom.
function C.IsUsingKeyboard() return not M.on_pad() end
function C.IsInputDisabled() return not M.on_pad() end

-- Les dictionnaires de textures du jeu, par leur nom.
function C.RequestStreamedTextureDict(name) RequestStreamedTxd(M.code64(name)) end
function C.HasStreamedTextureDictLoaded(name) return HasStreamedTxdLoaded(M.code64(name)) end
function C.SetStreamedTextureDictAsNoLongerNeeded(name) SetStreamedTxdAsNoLongerNeeded(M.code64(name)) end

function C.AddBlipForCoord(...) return BlipAddForCoords('blip_style_activity', (place(...))) end
function C.GetBlipInfoIdCoord(blip) return GetBlipCoords(blip) end
function C.SetBlipAsShortRange(blip, short)
    if on(short) then BlipAddModifier(blip, 'blip_modifier_short_range') else BlipRemoveModifier(blip, 'blip_modifier_short_range') end
end

function C.HideHelpTextThisFrame()
    HideHudComponentThisFrame(24)
    HideHudComponentThisFrame(51)
end

-- Un nom de véhicule déjà lisible : GetLabelText le rend tel quel.
function C.GetDisplayNameFromVehicleModel(model)
    local wanted = hash(model)
    for _, entry in ipairs(GetModelCatalog('vehicles')) do
        if hash(entry.hash) == wanted then return entry.label ~= '' and entry.label or entry.name end
    end
    return 'CARNOTFOUND'
end
function C.GetLabelText(text) return text end

-- ---------------------------------------------------------------------------------------------------------------
-- Les caméras. Les rotations sont en degrés, comme dans le jeu précédent ; SetCamRot et GetCamRot du jeu sont en radians.

function C.CreateCam(kind, active) return CreateCamera(kind, on(active)) end
function C.CreateCamWithParams(kind, x, y, z, rx, ry, rz, fov, active, order)
    return CreateCameraWithParams(kind, vector3(x, y, z), vector3(math.rad(rx or 0), math.rad(ry or 0), math.rad(rz or 0)), fov or 50.0, on(active), order or 2)
end
-- À rappeler à chaque image : la cible bouge.
function C.PointCamAtPedBone(cam, ped, bone, x, y, z) PointCamAtCoord(cam, GetPedBoneCoords(ped, bone, vector3(x or 0.0, y or 0.0, z or 0.0))) end
function C.NewLoadSceneStart(x, y, z, dx, dy, dz, radius, flags) return LoadSceneStart(vector3(x, y, z), vector3(dx, dy, dz), radius, flags or 0) end
function C.NewLoadSceneStartSphere(x, y, z, radius, flags) return LoadSceneStartSphere(vector3(x, y, z), radius, flags or 0) end
function C.NewLoadSceneStop() LoadSceneStop() end
function C.IsNewLoadSceneLoaded() return IsLoadSceneLoaded() end

-- ---------------------------------------------------------------------------------------------------------------
-- Les gestes.

-- Les drapeaux traduits : 1 en boucle, 16 haut du corps, 32 par-dessus la marche (48 et 49, les plus courants, donnent les deux). Les autres sont
-- ignorés. Le dictionnaire doit être chargé (RequestAnimDict).
function C.TaskPlayAnim(ped, dict, clip, blendIn, blendOut, duration, flag, phase)
    if not HasAnimDictLoaded(dict) then return end
    local function fade(speed)
        speed = math.abs(speed or 8.0)
        return speed >= 1000 and 0.0 or 1.0 / math.max(speed, 0.01)
    end
    flag = math.floor(flag or 0)
    local upper, layer = bit32.btest(flag, 16), bit32.btest(flag, 32)
    PlayEntityScriptedAnim(ped, block('anim', { dict = hash(dict), clip = hash(clip), phase = phase or 0.0, part = upper and KNOWN.value.upper_body,
        blend_in = fade(blendIn), blend_out = fade(blendOut), duration = math.floor(duration or -1), loop = bit32.btest(flag, 1) and 1, layer = layer and 1 }))
end
function C.RequestAnimSet(name) RequestClipSet(name) end
function C.HasAnimSetLoaded(name) return HasClipSetLoaded(name) end
function C.RemoveAnimSet(name) RemoveClipSet(name) end
function C.TaskStartScenarioInPlace(ped, name, duration, intro) TaskStartScenarioInPlaceHash(ped, hash(name), math.floor(duration or 0), on(intro), 0, -1.0, false) end
function C.IsPedUsingScenario(ped, name) return IsPedUsingScenarioHash(ped, hash(name)) end
function C.SetScenarioGroupEnabled(name, enabled) SetScenarioGroupEnabledHash(hash(name), on(enabled)) end

-- ---------------------------------------------------------------------------------------------------------------
-- Les personnages.

function C.GetPedArmour(ped) return math.floor(GetPedTotalArmour(ped)) end
function C.SetPlayerInvincible(player, invincible)
    local ped = GetPlayerPed(player)
    if ped ~= 0 then SetEntityInvincible(ped, on(invincible)) end
end
function C.GetPlayerInvincible(player)
    local ped = GetPlayerPed(player)
    return ped ~= 0 and not GetEntityCanBeDamaged(ped)
end
-- Il tombe `duration` ms au moins ; les derniers arguments du jeu précédent sont sans effet.
function C.SetPedToRagdoll(ped, duration, longest)
    local low = math.floor(duration or 1000)
    return M.inner(15017)(ped, block('ragdoll', { shortest = low, longest = math.floor(longest or low) }))
end
-- L'allure, le délai en ms, le cap d'arrivée en degrés (40000 : n'importe lequel).
function C.TaskGoStraightToCoord(ped, x, y, z, speed, timeout, heading, slide)
    heading = heading or 40000.0
    M.inner(13201)(ped, block('walk', { x = x, y = y, z = z, speed = speed or 1.0, timeout = math.floor(timeout or -1), slide = slide or 0.5,
        heading = heading < 40000 and math.rad(heading) or heading }))
end
function C.GetSelectedPedWeapon(ped)
    local found, weapon = GetCurrentPedWeapon(ped, 0, false)
    return found and weapon or GetDefaultUnarmedWeaponHash()
end
function C.SetPedAmmo(ped, weapon, ammo)
    local kind = GetPedAmmoTypeFromWeapon(ped, weapon)
    if kind ~= 0 then SetPedAmmoByType(ped, kind, math.floor(ammo)) end
end
function C.GetAmmoInPedWeapon(ped, weapon)
    local kind = GetPedAmmoTypeFromWeapon(ped, weapon)
    return kind ~= 0 and GetPedAmmoByType(ped, kind) or 0
end
function C.AddAmmoToPed(ped, weapon, ammo) C.SetPedAmmo(ped, weapon, C.GetAmmoInPedWeapon(ped, weapon) + ammo) end
function C.SetPedCanSwitchWeapon(ped, can) EnableWeaponSelection(ped, on(can)) end
function C.SetPlayerWantedLevel(player, level)
    local ped = GetPlayerPed(player)
    if ped ~= 0 then SetWantedLevelForPed(ped, math.floor(level)) end
end

-- ---------------------------------------------------------------------------------------------------------------
-- Les véhicules.

function C.GetVehiclePedIsIn(ped) return GetVehiclePedIsUsing(ped, false) end
function C.GetVehiclePedIsTryingToEnter(ped) return GetVehiclePedIsEntering(ped, false) end
function C.TaskLeaveVehicle(ped, _vehicle, flags) TaskLeaveAnyVehicle(ped, 0, flags or 0) end
function C.SetPedCoordsKeepVehicle(ped, ...)
    local vehicle = GetVehiclePedIsUsing(ped, false)
    SetEntityCoords(vehicle ~= 0 and vehicle or ped, (place(...)), false, true, true, false, -1.0)
end
-- Dans un fil : attend la création.
function C.CreatePedInsideVehicle(vehicle, kind, model, seat)
    seat = seat or -1
    if not DoesEntityExist(vehicle) or (seat ~= -2 and not IsVehicleSeatFree(vehicle, seat)) then return 0 end
    local at = GetEntityCoords(vehicle)
    local ped = CreatePed(kind, model, at.x, at.y, at.z, 0.0)
    -- Un personnage tout juste né ne prend pas toujours sa place du premier coup.
    local limit = GetGameTimer() + 2000
    while ped ~= 0 and GetVehiclePedIsUsing(ped, false) ~= vehicle and GetGameTimer() < limit do
        SetPedIntoVehicle(ped, vehicle, seat)
        Wait(100)
    end
    return ped
end
function C.IsVehicleDoorDamaged(vehicle, door) return IsVehicleDoorBroken(vehicle, door) end
function C.IsAnyVehicleNearPoint(...)
    local at, radius = place(...)
    for _, vehicle in ipairs(GetGamePool('CVehicle')) do
        if #(GetEntityCoords(vehicle) - at) <= radius then return true end
    end
    return false
end

local categories
local function riding(ped, category)
    local vehicle = GetVehiclePedIsUsing(ped, false)
    if vehicle == 0 then return false end
    if not categories then
        categories = {}
        for _, entry in ipairs(GetModelCatalog('vehicles')) do categories[hash(entry.hash)] = entry.category end
    end
    local model = GetEntityModel(vehicle)
    return type(model) == 'number' and categories[hash(model)] == category
end
-- Les classes du jeu précédent que le catalogue distingue ; une voiture est « berline » (1).
local CLASSES = {
    ['moto'] = 8, ['scooter'] = 8, ['quad'] = 9, ['vélo'] = 13, ['trottinette électrique'] = 13, ['bateau'] = 14, ['moto nautique'] = 14, ['hélicoptère'] = 15,
    ['avion'] = 16, ['aéronef'] = 16, ['flotteur'] = 14, ['bus'] = 17, ['ambulance'] = 18, ['véhicule militaire'] = 19, ['char'] = 19, ['camion'] = 20,
    ['fourgon'] = 12, ['fourgon blindé'] = 12, ['transport blindé'] = 12, ['utilitaire'] = 11, ['remorque'] = 11, ['engin de chantier'] = 10,
    ['engin industriel'] = 10, ['engin agricole'] = 11, ['train'] = 21,
}
function C.GetVehicleClassFromName(model)
    local wanted = hash(model)
    for _, entry in ipairs(GetModelCatalog('vehicles')) do
        if hash(entry.hash) == wanted then return CLASSES[entry.category] or 1 end
    end
    return 1
end
function C.GetVehicleClass(vehicle)
    local model = GetEntityModel(vehicle)
    return type(model) == 'number' and C.GetVehicleClassFromName(model) or 1
end
function C.IsPedInAnyPlane(ped) return riding(ped, 'avion') end
function C.IsPedInAnyHeli(ped) return riding(ped, 'hélicoptère') end
function C.IsPedInAnyBoat(ped)
    local vehicle = GetVehiclePedIsUsing(ped, false)
    return vehicle ~= 0 and IsThisModelABoat(GetEntityModel(vehicle))
end

-- ---------------------------------------------------------------------------------------------------------------
-- Les entités et les calculs.

function C.DeleteObject(object) DeleteEntity(object) end
function C.GetEntityForwardX(entity) return norm(GetEntityForwardVector(entity) * vector3(1.0, 1.0, 0.0)).x end
function C.GetEntityForwardY(entity) return norm(GetEntityForwardVector(entity) * vector3(1.0, 1.0, 0.0)).y end
-- L'avant, la droite, le haut, la position.
function C.GetEntityMatrix(entity)
    local at, forward = GetEntityCoords(entity), GetEntityForwardVector(entity)
    local right = GetOffsetFromEntityInWorldCoords(entity, vector3(1.0, 0.0, 0.0)) - at
    return forward, right, vector.cross(right, forward), at
end
function C.NetworkGetEntityIsNetworked(entity) return DoesEntityExist(entity) and NetworkGetNetworkIdFromEntity(entity) ~= 0 end
-- Le jeu qui simule une entité ne change pas sur demande : il suit le conducteur et le joueur le plus proche. Côté serveur, les natives sur une
-- entité vont au bon jeu toutes seules.
function C.NetworkHasControlOfEntity(entity) return DoesEntityExist(entity) and M.simulates(entity) end
function C.NetworkRequestControlOfEntity(entity) return C.NetworkHasControlOfEntity(entity) end
function C.NetworkDoesEntityExistWithNetworkId(id) return NetworkDoesNetworkIdExist(id) end
function C.GetDistanceBetweenCoords(x1, y1, z1, x2, y2, z2, withHeight)
    if not on(withHeight) then z1, z2 = 0.0, 0.0 end
    return #(vector3(x1, y1, z1) - vector3(x2, y2, z2))
end
-- En degrés.
function C.Sin(angle) return math.sin(math.rad(angle)) end
function C.Cos(angle) return math.cos(math.rad(angle)) end
function C.Round(x) return math.floor(x + 0.5) end
function C.GetCloudTimeAsInt() return GetUnixTimeSeconds() end

-- ---------------------------------------------------------------------------------------------------------------
-- La météo : les noms du jeu (AM_Sunny, AM_Rain…), et les plus courants du jeu précédent.

local function weather(name) return type(name) == 'string' and KNOWN.weather[name:upper()] or name end
function C.SetWeatherTypeNow(name) SetWeatherType(weather(name), true, true, false, 0.0, false, false) end
function C.SetWeatherTypePersist(name) SetWeatherType(weather(name), false, true, false, 0.0, false, false) end
function C.SetWeatherTypeNowPersist(name)
    C.SetWeatherTypeNow(name)
    SetWeatherTypeFrozen(true)
end

-- ---------------------------------------------------------------------------------------------------------------
-- Les sons de menu.

-- Les noms du jeu précédent, et le son des menus du jeu qui tient le même rôle.
local SOUNDS, MENU_SET = KNOWN.sound, KNOWN.value.menu_sounds
local sets, virtual = {}, {}

local function soundset(name)
    local id = sets[name]
    if id then return id end
    id = RequestSoundSet(name, false)
    if id < 0 then return nil end
    sets[name] = id
    LoadSoundSet(id)
    local limit = GetGameTimer() + 3000
    while not HasSoundSetLoaded(id) and GetGameTimer() < limit do Wait(0) end
    return id
end

-- soundId : −1, ou un numéro de GetSoundId pour le suivre. Un ensemble du jeu se donne par son nom ; un nom connu du jeu précédent joue le son de menu
-- équivalent ; un autre ne joue rien.
function C.PlaySoundFrontend(soundId, name, set)
    CreateThread(function()
        local known = type(name) == 'string' and SOUNDS[name:upper()]
        local from = known and MENU_SET or set or MENU_SET
        local id = from and soundset(from)
        local wanted = known or name
        if not id or not DoesSoundSetHaveSound(id, wanted) then return end
        local sound = CreateSound(id, wanted, block('sound'))
        if sound < 0 then return end
        if virtual[soundId] ~= nil then virtual[soundId] = sound end
        PlaySound(sound, block('play'))
        Wait(100)
        local limit = GetGameTimer() + 60000
        while IsSoundPlaying(sound) and GetGameTimer() < limit do Wait(50) end
        if virtual[soundId] == sound then virtual[soundId] = false end
        ReleaseSound(sound)
    end)
end
function C.GetSoundId()
    -- Au-dessus des numéros du jeu (0 à 99) : le sien n'arrive qu'au moment de jouer.
    local id = 1000
    while virtual[id] ~= nil do id = id + 1 end
    virtual[id] = false
    return id
end
function C.HasSoundFinished(soundId) return not virtual[soundId] end
function C.ReleaseSoundId(soundId)
    if virtual[soundId] then ReleaseSound(virtual[soundId]) end
    virtual[soundId] = nil
end

return C
