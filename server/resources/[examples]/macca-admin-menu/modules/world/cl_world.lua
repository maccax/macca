-- Authors : Macca
-- Date    : 2026-12-06
-- Desc    : le monde de tout le serveur : l'heure, la météo et la population

-- Les météos du jeu.
local WEATHERS = {
    { name = 'am_sunny', label = 'Soleil' },
    { name = 'am_clear', label = 'Dégagé' },
    { name = 'am_overcast', label = 'Couvert' },
    { name = 'am_fog', label = 'Brouillard' },
    { name = 'am_heavyrain', label = 'Pluie' },
    { name = 'thunderstorm', label = 'Orage' },
    { name = 'am_hurricane', label = 'Ouragan' },
}

local OPTIONS = {}
for i, m in ipairs(WEATHERS) do
    OPTIONS[i] = { label = m.label }
end

-- Le temps qu'il fait ; celui qu'on vient de demander, le temps qu'il arrive ; 0 : un autre que ceux de la liste.
local WEATHER_FADE_MS = 20000
local asked, asked_at = 0, -WEATHER_FADE_MS
local function weather_now()
    if GetGameTimer() - asked_at < WEATHER_FADE_MS then return asked end
    local now = GetNextWeatherTypeHashName() % 4294967296
    for i, m in ipairs(WEATHERS) do if GetHashKey(m.name) % 4294967296 == now then return i end end
    return 0
end

-- La population : trois réglages du serveur (config_cl.cfg). Le menu les change par lui (sv_world.lua), pour tous, jusqu'à son prochain lancement.
local POPULATION = {
    { convar = 'population_vehicleDensity', label = 'Circulation', description = 'Les voitures qui roulent autour de vous.' },
    { convar = 'population_parkedVehicleDensity', label = 'Voitures garées', description = 'Les voitures garées le long des rues.' },
    { convar = 'population_pedDensity', label = 'Passants', description = 'Les personnes dans les rues.' },
}

-- La valeur en pourcentage (0 à 100) : celle choisie dans le menu (la convar suit un peu plus tard, par le serveur),
-- sinon celle de la convar ; absente ou illisible : 100 (le jeu sans réglage).
State.population = {}
local function percent(convar)
    if State.population[convar] then return State.population[convar] end
    local v = tonumber(GetConvar(convar, '1.0')) or 1.0
    return math.floor(math.max(0.0, math.min(1.0, v)) * 100 + 0.5)
end

-- Les policiers valent pour tout le serveur ; les trains et les bateaux, pour votre jeu.
State.police, State.trains, State.boats = true, true, true

Levels.population = function()
    local items = {}
    for _, p in ipairs(POPULATION) do
        items[#items + 1] = {
            type = 'slider',
            label = p.label,
            description = p.description .. ' En % de ce que le jeu met de lui-même : ← → par pas de 10.',
            min = 0,
            max = 100,
            step = 10,
            value = percent(p.convar),
            change = function(value)
                local v = math.max(0, math.min(100, math.floor(tonumber(value) or 0)))
                State.population[p.convar] = v
                TriggerServerEvent('macca-admin-menu:population', p.convar, v / 100)
                return ('%s : %d %%.'):format(p.label, v)
            end,
        }
    end
    items[#items + 1] = { type = 'separator', label = 'Ce qui apparaît' }
    items[#items + 1] = {
        type = 'checkbox',
        label = 'Policiers',
        description = 'Des policiers dans les rues, pour tout le serveur.',
        value = State.police,
        change = function(enabled)
            State.police = enabled == true
            TriggerServerEvent('macca-admin-menu:world', 'cops', State.police)
            return State.police and 'Des policiers apparaissent.' or 'Plus de nouveaux policiers.'
        end,
    }
    items[#items + 1] = {
        type = 'checkbox',
        label = 'Trains',
        description = 'Les trains qui circulent, dans votre jeu.',
        value = State.trains,
        change = function(enabled)
            State.trains = enabled == true
            SetRandomTrains(State.trains)
            return State.trains and 'Les trains circulent.' or 'Plus de nouveaux trains.'
        end,
    }
    items[#items + 1] = {
        type = 'checkbox',
        label = 'Bateaux',
        description = 'Les bateaux sur l’eau, dans votre jeu.',
        value = State.boats,
        change = function(enabled)
            State.boats = enabled == true
            SetRandomBoats(State.boats)
            return State.boats and 'Les bateaux naviguent.' or 'Plus de nouveaux bateaux.'
        end,
    }
    return { title = 'Population', subtitle = 'Monde', items = items }
end

Levels.world = function()
    return {
        title = 'Monde',
        items = {
            {
                type = 'slider',
                label = 'Heure',
                description = 'L’heure de tout le serveur : ← → pour l’avancer ou la reculer.',
                min = 0,
                max = 23,
                step = 1,
                value = GetClockHours(),
                change = function(value)
                    local h = math.floor(tonumber(value) or 12) % 24
                    TriggerServerEvent('macca-admin-menu:world', 'hour', h)
                    Refresh(400)
                    return ('Il est %d h pour tout le monde.'):format(h)
                end,
            },
            {
                type = 'list',
                label = 'Météo',
                description = 'Le temps de tout le serveur ; il change en une quinzaine de secondes.',
                options = OPTIONS,
                value = weather_now(),
                change = function(slot)
                    local m = WEATHERS[tonumber(slot) or 0]
                    if not m then error(('météo inconnue : %s'):format(tostring(slot))) end
                    TriggerServerEvent('macca-admin-menu:world', 'weather', m.name)
                    asked, asked_at = tonumber(slot), GetGameTimer()
                    return ('Météo : %s.'):format(m.label)
                end,
            },
            {
                label = 'Population',
                description = 'La circulation, les voitures garées, les passants ; les policiers, les trains, les bateaux.',
                submenu = 'population',
            },
        },
    }
end
