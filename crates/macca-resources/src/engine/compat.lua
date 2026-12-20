-- Les fonctions du jeu précédent refaites qui attendent le jeu ou écoutent un événement ; toutes les autres sont en Rust (`screen.rs`, `things.rs`,
-- `commands.rs`). Mêmes noms, mêmes arguments, mêmes unités. Côté client. Chargé par une ressource au premier appel d'un de ces noms
-- (`prelude.lua`) ; une native du jeu du même nom passe toujours devant.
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
    for what, kind, place in fields:gmatch('(%S+):(%a%d*):(%d+)') do
        local value = what:sub(1, 1) == '=' and tonumber(what:sub(2)) or given and given[what]
        if value then
            made[#made + 1] = string.rep('\0', tonumber(place) - at) .. string.pack('<' .. kind, value)
            at = tonumber(place) + string.packsize('<' .. kind)
        end
    end
    return table.concat(made) .. string.rep('\0', tonumber(size) - at)
end

-- Une position en trois nombres ou en un vecteur, et ce qui suit.
local function place(x, y, z, ...)
    if type(x) ~= 'number' then return x, y, z, ... end
    return vector3(x, y, z), ...
end

-- ---------------------------------------------------------------------------------------------------------------
-- Le fondu au noir.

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

-- ---------------------------------------------------------------------------------------------------------------
-- Les véhicules et les entités.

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

function C.DeleteObject(object) DeleteEntity(object) end
function C.NetworkDoesEntityExistWithNetworkId(id) return NetworkDoesNetworkIdExist(id) end

-- ---------------------------------------------------------------------------------------------------------------
-- La météo : les noms du jeu (AM_Sunny, AM_Rain…), et les plus courants du jeu précédent.

-- L'heure de ce joueur seul : macca-world cesse de suivre celle du serveur jusqu'à NetworkClearClockTimeOverride.
function C.NetworkOverrideClockTime(hours, minutes, seconds)
    hours, minutes, seconds = math.floor(hours) % 24, math.clamp(math.floor(minutes), 0, 59), math.clamp(math.floor(seconds or 0), 0, 59)
    TriggerEvent('macca-world:client:clock', GetCurrentResourceName(), hours, minutes, seconds)
    SetClockTime(hours, minutes, seconds, false)
end
function C.NetworkClearClockTimeOverride() TriggerEvent('macca-world:client:clock', GetCurrentResourceName()) end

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
local sets, virtual = {}, M.sounds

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
local function play(soundId, name, set, playback)
    CreateThread(function()
        local known = type(name) == 'string' and SOUNDS[name:upper()]
        local from = known and MENU_SET or set or MENU_SET
        local id = from and soundset(from)
        local wanted = known or name
        if not id or not DoesSoundSetHaveSound(id, wanted) then return end
        local sound = CreateSound(id, wanted, block('sound'))
        if sound < 0 then return end
        if virtual[soundId] ~= nil then virtual[soundId] = sound end
        PlaySound(sound, playback)
        Wait(100)
        local limit = GetGameTimer() + 60000
        while IsSoundPlaying(sound) and GetGameTimer() < limit do Wait(50) end
        if virtual[soundId] == sound then virtual[soundId] = false end
        ReleaseSound(sound)
    end)
end
function C.PlaySoundFrontend(soundId, name, set) play(soundId, name, set, block('play')) end
function C.PlaySoundFromEntity(soundId, name, entity, set) play(soundId, name, set, block('play_entity', { entity = M.reference(entity) })) end
function C.PlaySoundFromCoord(soundId, name, ...)
    local at, set = place(...)
    play(soundId, name, set, block('play_place', { x = at.x, y = at.y, z = at.z }))
end
-- Un ensemble de sons du jeu, par son nom ; un nom du jeu précédent n'a rien à charger.
function C.RequestScriptAudioBank(name)
    CreateThread(function() soundset(name) end)
    return sets[name] == nil or HasSoundSetLoaded(sets[name])
end
function C.RequestAmbientAudioBank(name) return C.RequestScriptAudioBank(name) end
function C.RequestMissionAudioBank(name) return C.RequestScriptAudioBank(name) end
function C.ReleaseNamedScriptAudioBank(name)
    if sets[name] then ReleaseSoundSet(sets[name]) end
    sets[name] = nil
end
function C.ReleaseScriptAudioBank() end
function C.ReleaseAmbientAudioBank() end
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
