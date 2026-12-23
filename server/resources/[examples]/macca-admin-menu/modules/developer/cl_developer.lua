-- Authors : Macca
-- Date    : 2026-12-23
-- Desc    : pour les développeurs : vos coordonnées, ce que vous regardez, et les scripts du jeu à couper

State.coordinates = false
State.looking = false
State.scripts = {}

-- Les scripts du jeu qu'on peut couper sans le casser (SetGameScriptEnabled).
local SCRIPTS = {
    { program = 'acthub', label = 'Inscriptions aux activités', description = 'Les personnages, les invites et les véhicules des lieux d’activité.' },
    { program = 'worldshops', label = 'Magasins', description = 'Les invites et l’accueil des magasins ; le vendeur et la musique restent.' },
    { program = 0x9EDAAB12, label = 'Défis chronométrés', description = 'Les défis que le jeu lance en ville.' },
}
local KINDS = { 'personnage', 'véhicule', 'objet' }
local EVERYTHING, FAR = -1, 60.0

local function round(n) return ('%.2f'):format(n) end

-- Ce que la caméra regarde, jusqu'à soixante mètres.
local function seen()
    local from, turn = GetFinalRenderedCamCoord(), GetFinalRenderedCamRot(2)
    local yaw, tilt = math.rad(turn.z), math.rad(turn.x)
    local ahead = vector3(-math.sin(yaw) * math.cos(tilt), math.cos(yaw) * math.cos(tilt), math.sin(tilt))
    local ray = StartExpensiveSynchronousShapeTestLosProbe(from, from + ahead * FAR, EVERYTHING, PlayerPedId(), 7)
    local _, hit, point, _, entity = GetShapeTestResult(ray, false)
    if hit ~= 1 then return { 'Rien à moins de 60 m' } end
    if entity == 0 then return { 'Le décor', ('%s, %s, %s'):format(round(point.x), round(point.y), round(point.z)) } end
    local at = GetEntityCoords(entity)
    return {
        ('%s %d'):format(KINDS[GetEntityType(entity)] or 'entité', entity),
        ('modèle 0x%08X'):format(GetEntityModel(entity) % 4294967296),
        ('réseau %s · joueur %s'):format(NetworkGetEntityIsNetworked(entity) and NetworkGetNetworkIdFromEntity(entity) or 'non', NetworkGetEntityOwner(entity)),
        ('%s, %s, %s · %s°'):format(round(at.x), round(at.y), round(at.z), round(GetEntityHeading(entity))),
    }
end

-- Une fiche dans un coin de l'écran, relue quatre fois par seconde tant qu'une des deux cases est cochée.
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
                blocks[#blocks + 1] = { title = 'Vous', lines = { ('%s, %s, %s'):format(round(at.x), round(at.y), round(at.z)), ('cap %s°'):format(round(GetEntityHeading(ped))) } }
            end
            if State.looking then blocks[#blocks + 1] = { title = 'Ce que vous regardez', lines = seen() } end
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
            label = 'Vos coordonnées',
            description = 'À droite de l’écran, en direct.',
            value = State.coordinates,
            change = function(enabled) State.coordinates = enabled == true sheet() end,
        },
        {
            type = 'checkbox',
            label = 'Ce que vous regardez',
            description = 'Son modèle, son numéro, sa place, et le joueur qui le simule.',
            value = State.looking,
            change = function(enabled) State.looking = enabled == true sheet() end,
        },
        {
            label = 'Écrire ma position',
            description = 'Dans la console F8, prête à coller dans un script.',
            action = function()
                local ped = PlayerPedId()
                local at = GetEntityCoords(ped)
                print(('vector4(%s, %s, %s, %s)'):format(round(at.x), round(at.y), round(at.z), round(GetEntityHeading(ped))))
                return 'Écrite dans la console F8.'
            end,
        },
        { type = 'separator', label = 'Scripts du jeu' },
    }
    for _, script in ipairs(SCRIPTS) do
        items[#items + 1] = {
            type = 'checkbox',
            label = script.label,
            description = script.description .. ' Décoché, le script ne démarre plus dans votre jeu.',
            value = State.scripts[script.program] ~= false,
            change = function(enabled)
                State.scripts[script.program] = enabled == true
                SetGameScriptEnabled(script.program, enabled == true)
                return enabled and 'Il redémarrera.' or 'Coupé dans votre jeu.'
            end,
        }
    end
    return { title = 'Développeur', items = items }
end
