-- Authors : Macca
-- Date    : 2026-12-23
-- Desc    : « Ma voiture » : celle où l'on est assis, sinon la dernière apparue ; la réparer, la retourner, l'ouvrir, la peindre

-- Les véhicules que ce menu a fait apparaître, du plus ancien au plus récent.
Spawned = {}

State.indestructible = false
-- Les phares choisis, par voiture : le jeu ne dit pas ce qu'on lui a demandé.
State.lights = {}

local NEAR = 150.0
local NONE = 'Montez dans un véhicule, ou faites-en apparaître un.'

function MyCar()
    local ped = PlayerPedId()
    local seated = GetVehiclePedIsUsing(ped)
    if seated ~= 0 and GetEntityType(seated) == 2 then return seated end
    local here = GetEntityCoords(ped)
    for i = #Spawned, 1, -1 do
        local car = Spawned[i]
        if GetEntityType(car) == 2 and #(GetEntityCoords(car) - here) < NEAR then return car end
    end
end

-- Une ligne qui agit sur la voiture : `act(car, value)` rend le message.
local function on_car(act)
    return function(value)
        local car = MyCar()
        if not car then return NONE end
        return act(car, value)
    end
end

-- Plus rien ne l'abîme ni ne la casse ; décoché, le jeu reprend la main.
function SetIndestructible(car, enabled)
    SetEntityCanBeDamaged(car, not enabled)
    SetVehicleCanBeVisiblyDamaged(car, not enabled)
    SetVehicleCanBreak(car, not enabled)
    SetVehicleWheelsCanBreak(car, not enabled)
    SetVehicleEngineCanDegrade(car, not enabled)
    SetVehicleHasUnbreakableLights(car, enabled)
    SetVehicleHasStrongAxles(car, enabled)
end

local function repair(car)
    -- Une épave ne se répare qu'à moitié : la même, neuve, prend sa place.
    if IsEntityDead(car) or GetVehicleEngineHealth(car) <= 0.0 then
        for _, m in ipairs(Catalog('vehicles')) do
            if m.hash % 4294967296 == GetEntityModel(car) % 4294967296 then
                CreateThread(function() Spawn(m, car) end)
                return 'C’était une épave : une neuve la remplace.'
            end
        end
    end
    ExtinguishEntityFire(car)
    SetVehicleFixed(car)
    -- L'état du moteur et de la carrosserie va de 0 à 1.
    SetVehicleEngineHealth(car, 1.0)
    SetVehicleBodyHealth(car, 1.0)
    SetVehicleDirtLevel(car, 0.0)
    return 'Comme neuve.'
end

local BOOST = 25.0
local LIGHTS = { { label = 'Selon l’heure' }, { label = 'Éteints' }, { label = 'Allumés' } }

Levels.my_car = function()
    local car = MyCar()
    if not car then
        return { title = 'Ma voiture', subtitle = 'Véhicules', items = { { label = 'Aucune voiture', description = NONE, disabled = true } } }
    end
    local seated = GetVehiclePedIsUsing(PlayerPedId()) == car
    return {
        title = 'Ma voiture',
        subtitle = seated and 'Celle où vous êtes assis' or 'La dernière apparue',
        items = {
            { label = 'Réparer', description = 'Remise à neuf, et lavée.', action = on_car(repair) },
            {
                type = 'checkbox',
                label = 'Indestructible',
                description = 'Vitres, roues, phares, moteur : plus rien ne l’abîme. Vaut aussi pour celles que vous ferez apparaître.',
                value = State.indestructible,
                change = on_car(function(v, enabled)
                    State.indestructible = enabled == true
                    SetIndestructible(v, State.indestructible)
                    return State.indestructible and 'Plus rien ne l’abîme.' or 'Elle peut de nouveau s’abîmer.'
                end),
            },
            {
                label = 'Retourner',
                description = 'La remettre sur ses roues.',
                action = on_car(function(v)
                    SetVehicleOnGroundProperly(v)
                    return 'Sur ses roues.'
                end),
            },
            {
                label = 'Booster',
                description = 'Un élan vers l’avant : 90 km/h de plus.',
                action = on_car(function(v)
                    SetVehicleForwardSpeed(v, GetEntitySpeed(v) + BOOST)
                    return 'Accrochez-vous.'
                end),
            },
            {
                type = 'checkbox',
                label = 'Moteur',
                description = 'L’allumer ou l’éteindre.',
                value = GetIsVehicleEngineRunning(car),
                change = on_car(function(v, enabled)
                    -- Éteint à la main, il ne repart pas tout seul.
                    SetVehicleEngineOn(v, enabled == true, true, enabled ~= true)
                    Refresh(400)
                    return enabled and 'Moteur allumé.' or 'Moteur éteint.'
                end),
            },
            {
                type = 'list',
                label = 'Phares',
                description = 'Laisser le jeu choisir, les éteindre ou les allumer.',
                options = LIGHTS,
                value = State.lights[car] or 1,
                change = on_car(function(v, choice)
                    choice = math.max(1, math.min(#LIGHTS, math.floor(tonumber(choice) or 1)))
                    State.lights[v] = choice
                    SetVehicleLights(v, choice - 1)
                    return ('Phares : %s.'):format(LIGHTS[choice].label:lower())
                end),
            },
            { label = 'Portes', description = 'Les ouvrir et les fermer, une par une ou toutes.', submenu = 'doors' },
            { label = 'Peinture', description = 'Ses couleurs et sa finition.', submenu = 'paint' },
        },
    }
end

local DOORS = { [0] = 'Avant gauche', 'Avant droite', 'Arrière gauche', 'Arrière droite', 'Capot', 'Coffre' }
local DOOR_MS = 900

Levels.doors = function()
    local car = MyCar()
    if not car then return Levels.my_car() end
    local items = {
        {
            label = 'Tout ouvrir',
            action = on_car(function(v)
                for door = 0, 5 do if GetIsDoorValid(v, door) then SetVehicleDoorOpen(v, door, false, false) end end
                Refresh(DOOR_MS)
                return 'Tout s’ouvre.'
            end),
        },
        {
            label = 'Tout fermer',
            action = on_car(function(v)
                SetVehicleDoorsShut(v, false)
                Refresh(DOOR_MS)
                return 'Tout se ferme.'
            end),
        },
        { type = 'separator', label = 'Une par une' },
    }
    for door = 0, 5 do
        if GetIsDoorValid(car, door) then
            local broken = IsVehicleDoorBroken(car, door)
            local open = not broken and GetVehicleDoorAngleRatio(car, door) > 0.05
            items[#items + 1] = {
                label = DOORS[door],
                trailing = broken and 'arrachée' or open and 'ouverte' or 'fermée',
                disabled = broken,
                description = broken and 'Réparez la voiture pour la retrouver.' or open and 'Entrée pour la fermer.' or 'Entrée pour l’ouvrir.',
                action = on_car(function(v)
                    if open then SetVehicleDoorShut(v, door, false) else SetVehicleDoorOpen(v, door, false, false) end
                    Refresh(DOOR_MS)
                end),
            }
        end
    end
    return { title = 'Portes', subtitle = 'Ma voiture', items = items }
end

-- ── La peinture ──────────────────────────────────────────────────────────────

-- Une couche de peinture est une pièce de la voiture : sa catégorie, par le nom que lui donne le jeu.
local LAYERS = {
    { category = 'paint1_colour', label = 'Couleur principale' },
    { category = 'paint2_colour', label = 'Couleur secondaire' },
    -- Les jantes : le jeu ne nomme pas cette catégorie.
    { category = 0x8AC08784, label = 'Jantes' },
}
local FINISHES = {
    { mod = 0x11682522, label = 'Métallisée' },
    { mod = 0xFB76CEB1, label = 'Simple' },
    { mod = 0x630AF3E6, label = 'Mate' },
    { mod = 0xE3F888F4, label = 'Usée' },
    { mod = 0xCF8F7112, label = 'Métal brossé' },
    { mod = 0xD7D4FABA, label = 'Chrome' },
}
local TINTS = { 'Blanc', 'Gris', 'Noir', 'Rouge', 'Orange', 'Jaune', 'Vert', 'Bleu', 'Violet', 'Rose', 'Marron' }

-- La teinte d'une couleur, et sa clarté de 0 à 1.
local function tint_of(r, g, b)
    r, g, b = r / 255, g / 255, b / 255
    local high, low = math.max(r, g, b), math.min(r, g, b)
    local light, spread = (high + low) / 2, high - low
    if spread < 0.07 or light > 0.93 or light < 0.06 then
        return light > 0.75 and 'Blanc' or light < 0.17 and 'Noir' or 'Gris', light
    end
    local hue
    if high == r then hue = ((g - b) / spread) % 6 elseif high == g then hue = (b - r) / spread + 2 else hue = (r - g) / spread + 4 end
    hue = hue * 60
    if hue < 14 or hue >= 345 then return 'Rouge', light end
    if hue < 45 then return (light < 0.38 or spread < 0.3) and 'Marron' or 'Orange', light end
    if hue < 68 then return 'Jaune', light end
    if hue < 170 then return 'Vert', light end
    if hue < 252 then return 'Bleu', light end
    if hue < 290 then return 'Violet', light end
    return 'Rose', light
end

-- Les couleurs d'une couche, par teinte, de la plus claire à la plus foncée ; lues une fois par modèle.
local palettes = {}
local function palette(car, category)
    local key = GetEntityModel(car) .. ':' .. category
    if palettes[key] then return palettes[key] end
    local found, seen = {}, {}
    for _, mod in ipairs(GetVehicleModsByCategory(car, category)) do
        local ok, r, g, b = GetVehicleModColorComponents(mod)
        if ok and not seen[mod] then
            seen[mod] = true
            local tint, light = tint_of(r, g, b)
            found[tint] = found[tint] or {}
            table.insert(found[tint], { mod = mod, light = light, swatch = ('#%02x%02x%02x'):format(r, g, b) })
        end
    end
    for _, shades in pairs(found) do table.sort(shades, function(a, b) return a.light > b.light end) end
    palettes[key] = found
    return found
end

local function same(a, b) return a % 4294967296 == b % 4294967296 end

Levels.paint = function()
    local car = MyCar()
    if not car then return Levels.my_car() end
    if not IsVehicleModdable(car) then
        return { title = 'Peinture', subtitle = 'Ma voiture', items = { { label = 'Sa peinture ne se change pas', disabled = true } } }
    end
    local items = {}
    for i, layer in ipairs(LAYERS) do
        local ok, r, g, b = GetVehicleModColorComponents(GetVehicleMod(car, layer.category))
        items[#items + 1] = {
            label = layer.label,
            swatch = ok and ('#%02x%02x%02x'):format(r, g, b) or nil,
            description = 'Entrée pour voir les teintes.',
            submenu = 'paint_layer:' .. i,
        }
    end
    local fitted, finishes, current = {}, {}, 0
    for _, mod in ipairs(GetVehicleModsByCategory(car, 'paint1_type')) do fitted[mod % 4294967296] = true end
    local now = GetVehicleMod(car, 'paint1_type')
    for _, finish in ipairs(FINISHES) do
        if fitted[finish.mod] then
            finishes[#finishes + 1] = finish
            if same(finish.mod, now) then current = #finishes end
        end
    end
    if #finishes > 0 then
        items[#items + 1] = {
            type = 'list',
            label = 'Finition',
            description = 'Celle de la couleur principale.',
            options = finishes,
            value = current,
            change = on_car(function(v, choice)
                local finish = finishes[tonumber(choice) or 0]
                if finish then SetVehicleMod(v, finish.mod) end
                Refresh(150)
            end),
        }
    end
    return { title = 'Peinture', subtitle = 'Ma voiture', items = items }
end

-- Une ligne par teinte : gauche et droite parcourent ses nuances, sur la voiture.
Levels.paint_layer = function(argument)
    local car, layer = MyCar(), LAYERS[tonumber(argument) or 0]
    if not car or not layer then return Levels.my_car() end
    local shades_of, now = palette(car, layer.category), GetVehicleMod(car, layer.category)
    local items = {}
    for _, tint in ipairs(TINTS) do
        local shades = shades_of[tint]
        if shades then
            local current, options = 0, {}
            for i, shade in ipairs(shades) do
                options[i] = { label = ('%d / %d'):format(i, #shades) }
                if same(shade.mod, now) then current = i end
            end
            items[#items + 1] = {
                type = 'list',
                label = tint,
                description = '← → pour passer d’une nuance à l’autre, de la plus claire à la plus foncée.',
                options = options,
                value = current,
                swatch = (shades[current] or shades[(#shades + 1) // 2]).swatch,
                change = on_car(function(v, choice)
                    local shade = shades[tonumber(choice) or 0]
                    if shade then SetVehicleMod(v, shade.mod) end
                    Refresh(150)
                end),
            }
        end
    end
    if #items == 0 then items[1] = { label = 'Aucune couleur pour cette voiture', disabled = true } end
    return { title = layer.label, subtitle = 'Peinture', items = items }
end
