-- Les fonctions que les scripts du jeu précédent appellent et que le jeu fait autrement : mêmes noms, mêmes arguments, mêmes unités. Côté client. Chargé
-- par une ressource au premier appel d'un de ces noms (`prelude.lua`) ; une native du jeu du même nom passe toujours devant.
-- Une page par fonction : docs/reference/functions.
local M = ...
local C = {}

-- Ce que cette version sait du jeu : des correspondances, des empreintes, la forme de ses blocs. Donné par l'hôte (`Host::compat_values`), une
-- ligne par valeur : la table, la clé, la valeur.
local KNOWN = { weather = {}, sound = {}, blip_view = {}, value = {}, block = {} }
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

-- Le texte : les réglages valent pour le prochain texte dessiné, puis reviennent au défaut.
local style, parts, entries = nil, {}, {}
local function plain() style = { font = 0, size = 0.5, r = 255, g = 255, b = 255, a = 255, align = 0, left = 0.0, right = 1.0, flags = 0 } end
plain()
local origin
function C.SetTextFont(font) style.font = math.floor(font or 0) end
function C.SetTextScale(_, size) style.size = size or 0.5 end
function C.SetTextColour(r, g, b, a) style.r, style.g, style.b, style.a = r or 255, g or 255, b or 255, a or 255 end
function C.SetTextCentre(centre) if on(centre) then style.align = 1 elseif style.align == 1 then style.align = 0 end end
function C.SetTextJustification(side) style.align = side == 0 and 1 or side == 2 and 2 or 0 end
function C.SetTextRightJustify(right) if on(right) then style.align = 2 elseif style.align == 2 then style.align = 0 end end
function C.SetTextWrap(left, right) style.left, style.right = left or 0.0, right or 1.0 end
function C.SetTextDropShadow() style.flags = bit32.bor(style.flags, 1) end
function C.SetTextDropshadow(distance) if (distance or 1) > 0 then C.SetTextDropShadow() end end
function C.SetTextOutline() style.flags = bit32.bor(style.flags, 2) end
-- Sans effet dans le jeu précédent non plus.
function C.SetTextEdge() end
function C.SetTextProportional() end

-- Un texte du jeu, par son étiquette, son empreinte, ou une clé de GetNameOfZone : une empreinte écrite en texte.
local function game_text(key) return M.label(type(key) == 'string' and key:find('^0[xX]%x+$') and tonumber(key) or key) end
function C.AddTextEntry(key, text) entries[key] = text end
function C.DoesTextLabelExist(key) return entries[key] ~= nil or game_text(key) ~= nil end
function C.BeginTextCommandDisplayText(label) parts = { label = label } end
function C.AddTextComponentSubstringPlayerName(text) parts[#parts + 1] = tostring(text) end
function C.AddTextComponentInteger(n) parts[#parts + 1] = ('%d'):format(n) end
function C.AddTextComponentFloat(x, decimals) parts[#parts + 1] = ('%.' .. math.floor(decimals or 2) .. 'f'):format(x) end
function C.AddTextComponentSubstringTextLabel(label) parts[#parts + 1] = entries[label] or label end

-- Le modèle de AddTextEntry (~a~, ~1~ : ce qui a été ajouté, dans l'ordre), sinon ce qui a été ajouté, bout à bout.
local function composed()
    local model, text = entries[parts.label] or parts.label ~= 'STRING' and game_text(parts.label), nil
    if model then
        local n = 0
        text = model:gsub('~[a1]~', function()
            n = n + 1
            return parts[n] or ''
        end)
    else
        text = #parts > 0 and table.concat(parts) or (parts.label ~= 'STRING' and parts.label or '')
    end
    parts = {}
    return text
end
-- Une commande dans le texte (~INPUT_CONTEXT~) : sa touche, ou son bouton si le joueur tient la manette.
local function with_keys(text)
    return (text:gsub('~(INPUT_[%w_]+)~', function(name)
        local label = M.control_label(name)
        return label and '~h~[' .. label .. ']~h~'
    end))
end
function C.EndTextCommandDisplayText(x, y)
    local text, s = with_keys(composed()), style
    plain()
    if text == '' then return end
    if origin then
        local seen, ox, oy = GetScreenCoordFromWorldCoord(origin)
        if not seen then return end
        x, y = x + ox, y + oy
    end
    M.text(text, x, y, s.size, s.font, s.r, s.g, s.b, s.a, s.align, s.left, s.right, s.flags)
end
-- L'aide : un cadre en haut à gauche, le même pour toutes les ressources. Redemandée à chaque image, elle part avec le dernier appel ;
-- demandée une fois, elle reste 5 s, ou la durée donnée.
local last_help = -1000
local function show_help(ms) M.banner(0, ms, with_keys(composed()), 0.015, 0.02, 0.36, 0, 255, 255, 255, 255, 0, 0.0, 0.27, 4) end
function C.BeginTextCommandDisplayHelp(label) parts = { label = label } end
function C.EndTextCommandDisplayHelp(_, _, _, duration)
    local now = GetGameTimer()
    local every_frame = now - last_help < 200
    last_help = now
    show_help(every_frame and 300 or duration and duration > 0 and duration or 5000)
end
function C.DisplayHelpTextThisFrame(label)
    parts = { label = label }
    show_help(100)
end
function C.ClearHelp() M.banner(0) end
function C.ClearAllHelpMessages() M.banner(0) end
function C.IsHelpMessageBeingDisplayed() return M.banner_shown(0) end
-- Le sous-titre, en bas au milieu.
function C.BeginTextCommandPrint(label) parts = { label = label } end
function C.EndTextCommandPrint(duration)
    M.banner(1, duration or 5000, with_keys(composed()), 0.5, 0.89, 0.48, 0, 255, 255, 255, 255, 1, 0.2, 0.8, 1)
end
function C.ClearPrints() M.banner(1) end
-- Le nom d'un repère sur la carte.
function C.BeginTextCommandSetBlipName(label) parts = { label = label } end
function C.EndTextCommandSetBlipName(blip) M.blip_name(blip, composed()) end
-- Le texte libre d'une invite du jeu ; UiPromptSetText ne prend qu'une étiquette.
function C.UiPromptSetLiteralText(prompt, text) return M.prompt_text(prompt, tostring(text)) end
-- Le point du monde d'où part le prochain texte, jusqu'à ClearDrawOrigin.
function C.SetDrawOrigin(...) origin = place(...) end
function C.ClearDrawOrigin() origin = nil end
-- Les anciens noms.
function C.SetTextEntry(label) C.BeginTextCommandDisplayText(label) end
function C.AddTextComponentString(text) C.AddTextComponentSubstringPlayerName(text) end
function C.DrawText(x, y) C.EndTextCommandDisplayText(x, y) end
function C.SetTextComponentFormat(label) C.BeginTextCommandDisplayHelp(label) end
function C.DisplayHelpTextFromStringLabel(...) C.EndTextCommandDisplayHelp(...) end
function C.SetTextEntry_2(label) C.BeginTextCommandPrint(label) end
function C.DrawSubtitleTimed(duration) C.EndTextCommandPrint(duration) end
function C.AddTextComponentSubstringKeyboardDisplay(text) C.AddTextComponentSubstringPlayerName(text) end
-- ---------------------------------------------------------------------------------------------------------------
-- Les formes dans le monde, pour cette image : derrière les murs, elles se cachent.

-- Trois nombres ou un vecteur, partout dans les arguments : les mêmes nombres à la suite.
local function flat(...)
    local out, n = {}, 0
    for i = 1, select('#', ...) do
        local v = select(i, ...)
        if type(v) == 'vector' then
            out[n + 1], out[n + 2], out[n + 3] = v.x, v.y, v.z
            n = n + 3
        else
            n = n + 1
            out[n] = v
        end
    end
    return out
end
local function bytes(a, from, opacity) return a[from] or 255, a[from + 1] or 255, a[from + 2] or 255, a[from + 3] or opacity or 255 end

-- bob : il monte et descend ; face : tourné vers la caméra ; spin : il tourne.
function C.DrawMarker(...)
    local a = flat(...)
    local x, y, z, turn, now = a[2], a[3], a[4], a[10] or 0.0, GetGameTimer()
    if on(a[18]) then z = z + math.sin(now / 400) * 0.12 end
    if on(a[19]) then
        local eye = GetGameplayCamCoord()
        turn = math.deg(math.atan2(eye.y - y, eye.x - x)) + 90
    end
    if on(a[21]) then turn = turn + now * 0.09 % 360 end
    M.shape(0, a[1], x, y, z, a[5] or 0.0, a[6] or 0.0, a[7] or 0.0, a[8] or 0.0, a[9] or 0.0, turn, a[11] or 1.0, a[12] or 1.0, a[13] or 1.0, bytes(a, 14))
end
function C.DrawLine(...)
    local a = flat(...)
    M.shape(1, a[1], a[2], a[3], a[4], a[5], a[6], bytes(a, 7))
end
function C.DrawPoly(...)
    local a = flat(...)
    M.shape(2, a[1], a[2], a[3], a[4], a[5], a[6], a[7], a[8], a[9], bytes(a, 10))
end
function C.DrawBox(...)
    local a = flat(...)
    M.shape(3, a[1], a[2], a[3], a[4], a[5], a[6], bytes(a, 7))
end
-- L'opacité de DrawSphere va de 0 à 1.
function C.DrawSphere(...)
    local a = flat(...)
    M.shape(4, a[1], a[2], a[3], a[4], a[5] or 255, a[6] or 255, a[7] or 255, (a[8] or 1.0) * ((a[8] or 1.0) <= 1.0 and 255 or 1))
end

-- L'affichage du jeu, sans ou avec la mini-carte (34).
local HUD, RADAR = 124, 34
function C.HideHudAndRadarThisFrame() for c = 1, HUD do HideHudComponentThisFrame(c) end end
function C.DisplayHud(shown) for c = 1, HUD do if c ~= RADAR then SetHudComponentHidden(c, not on(shown)) end end end
-- Rien à garder sur les bords de l'écran.
function C.GetSafeZoneSize() return 1.0 end

-- ---------------------------------------------------------------------------------------------------------------
-- Les commandes : IsControlPressed et les autres prennent déjà les numéros du jeu précédent (prelude.lua).

function C.DisableAllControlActions() M.control_turn(nil, false) end
-- Le joueur perd ses commandes, jusqu'à ce qu'on les lui rende ou que la ressource s'arrête.
function C.SetPlayerControl(_, has) M.control_lock(not on(has)) end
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
-- Les couleurs des repères du jeu précédent, par leur numéro (rouge, vert, bleu) ; au-delà, 0xRRVVBBAA.
local BLIP_COLOURS = {
    [0] = 0xfefefe, 0xe03232, 0x71cb71, 0x5db6e5, 0xfefefe, 0xeec64e, 0xc25050, 0x9c6eaf, 0xfe7ac3, 0xf59d79, 0xb18f83, 0x8dcea7,
    0x70a8ae, 0xd3d1e7, 0x8f7e98, 0x6ac4bf, 0xd5c398, 0xea8e50, 0x97cae9, 0xb26287, 0x8d8d44, 0xa6755e, 0xafa8a8, 0xe78b93,
    0xbbd65b, 0x0c7b56, 0x7ac3fe, 0xab3ce6, 0xc2a18c, 0x365e95, 0x426976, 0xcfb489, 0xd3d1e7, 0xf09021, 0xfbbf1e, 0xf5e54b,
    0xe0daba, 0x4e4e4e, 0xf15757, 0xed972f, 0xa4b8c9, 0xaab7a7, 0x65b4d4, 0xabedab, 0xffae70, 0xf1f1f1, 0xecb442, 0xff7122,
    0xff6685, 0xe03232, 0x8a6de3, 0xff8b5c, 0x416420, 0xb3ddf3, 0x3a6479, 0xa0a0a0, 0x847232, 0x65b4d4, 0x525a83, 0xe03232,
    0xf0cb58, 0xcd3f98, 0xcfcfcf, 0x276a9f, 0xd87b1b, 0x8e8393, 0xf0cb58, 0x689f78, 0x5db6e5, 0x5db6e5, 0xeabe00, 0xf0cb58,
    0x000000, 0xe03232, 0x5db6e5, 0xe03232, 0x782323, 0x5db6e5, 0x3a6479, 0xe03232, 0x5db6e5, 0xf2a40c, 0xa4ccaa, 0xa854f2,
    0x65b4d4, 0x65b4d4,
}
local blip_colour, blip_alpha, blip_display = {}, {}, {}
function C.SetBlipColour(blip, colour)
    colour = math.floor(colour)
    local rgb = BLIP_COLOURS[colour] or bit32.rshift(bit32.band(colour, 0xffffffff), 8)
    if M.blip_tint(blip, rgb) then blip_colour[blip] = colour end
end
function C.GetBlipColour(blip) return blip_colour[blip] or 0 end
function C.SetBlipAlpha(blip, alpha)
    alpha = math.clamp(math.floor(alpha), 0, 255)
    if M.blip_opacity(blip, alpha) then blip_alpha[blip] = alpha end
end
function C.GetBlipAlpha(blip) return blip_alpha[blip] or 255 end
-- Où il se voit : 0 nulle part, 3 et 4 sur la carte seule, 5 et 9 sur le radar seul, 2, 6, 8 et 10 partout. Des états du jeu, posés et retirés.
function C.SetBlipDisplay(blip, display)
    local old, new = blip_display[blip], KNOWN.blip_view[tostring(display)]
    if old == new then return end
    if old then BlipRemoveModifier(blip, old) end
    if new then BlipAddModifier(blip, new) end
    blip_display[blip] = new
end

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
-- Un texte de la ressource, sinon du jeu, sinon la clé elle-même : GetDisplayNameFromVehicleModel rend déjà un nom lisible.
function C.GetLabelText(key) return entries[key] or game_text(key) or key end
function C.GetStreetNameFromHashKey(hash) return M.label(hash) or '' end
-- Le quartier, sinon la ville, sinon le secteur : 26 quartiers sur 182 ont un nom dans le jeu. En mer, rien.
function C.GetNameOfZone(x, y, z)
    local at = place(x, y, z)
    for level = 5, 3, -1 do
        local key = M.region(at.x, at.y, at.z, level)
        if key and M.label(key) then return ('0x%08x'):format(key) end
    end
    return ''
end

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
-- Sans effet ici : Macca partage déjà les entités, et la session est toujours prête.
function C.SetNetworkIdCanMigrate() end
function C.SetNetworkIdExistsOnAllMachines() end
function C.SetNetworkIdSyncToPlayer() end
function C.NetworkRegisterEntityAsNetworked() end
function C.NetworkIsSessionStarted() return true end
function C.IsNetworkLoadingScene() return false end
-- Le jeu peut retirer l'entité quand personne ne la voit plus.
function C.SetEntityAsNoLongerNeeded(entity)
    if IsEntityAPed(entity) then SetPedAsNoLongerNeeded(entity) elseif IsEntityAVehicle(entity) then SetVehicleAsNoLongerNeeded(entity) end
end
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
