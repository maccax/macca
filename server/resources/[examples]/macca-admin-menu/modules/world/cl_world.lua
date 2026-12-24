-- Authors : Macca
-- Date    : 2026-12-06
-- Desc    : the world of the whole server: the time, the weather and the population

-- The weathers of the game.
local WEATHERS = {
    { name = 'am_sunny', label = T('Sunny') },
    { name = 'am_clear', label = T('Clear') },
    { name = 'am_overcast', label = T('Overcast') },
    { name = 'am_fog', label = T('Fog') },
    { name = 'am_heavyrain', label = T('Rain') },
    { name = 'thunderstorm', label = T('Thunderstorm') },
    { name = 'am_hurricane', label = T('Hurricane') },
}

local OPTIONS = {}
for i, m in ipairs(WEATHERS) do
    OPTIONS[i] = { label = m.label }
end

-- The current weather; the one just asked for, until it comes; 0: one that is not in the list.
local WEATHER_FADE_MS = 20000
local asked, asked_at = 0, -WEATHER_FADE_MS
local function weather_now()
    if GetGameTimer() - asked_at < WEATHER_FADE_MS then return asked end
    local now = GetNextWeatherTypeHashName() % 4294967296
    for i, m in ipairs(WEATHERS) do if GetHashKey(m.name) % 4294967296 == now then return i end end
    return 0
end

-- The population: three settings of the server (config_cl.cfg). The menu changes them through it (sv_world.lua), for everyone, until it starts again.
local POPULATION = {
    { convar = 'population_vehicleDensity', label = T('Traffic'), description = T('The cars that drive around you.') },
    { convar = 'population_parkedVehicleDensity', label = T('Parked cars'), description = T('The cars parked along the streets.') },
    { convar = 'population_pedDensity', label = T('Passers-by'), description = T('The people in the streets.') },
}

-- The value in percent (0 to 100): the one chosen in the menu (the convar follows a little later, through the server),
-- else the one of the convar; missing or unreadable: 100 (the game on its own).
State.population = {}
local function percent(convar)
    if State.population[convar] then return State.population[convar] end
    local v = tonumber(GetConvar(convar, '1.0')) or 1.0
    return math.floor(math.max(0.0, math.min(1.0, v)) * 100 + 0.5)
end

-- The police officers count for the whole server; the trains and the boats, for your game.
State.police, State.trains, State.boats = true, true, true

Levels.population = function()
    local items = {}
    for _, p in ipairs(POPULATION) do
        items[#items + 1] = {
            type = 'slider',
            label = p.label,
            description = p.description .. T(' In % of what the game puts by itself: ← → in steps of 10.'),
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
    items[#items + 1] = { type = 'separator', label = T('What appears') }
    items[#items + 1] = {
        type = 'checkbox',
        label = T('Police officers'),
        description = T('Police officers in the streets, for the whole server.'),
        value = State.police,
        change = function(enabled)
            State.police = enabled == true
            TriggerServerEvent('macca-admin-menu:world', 'cops', State.police)
            return State.police and T('Police officers appear.') or T('No new police officers.')
        end,
    }
    items[#items + 1] = {
        type = 'checkbox',
        label = T('Trains'),
        description = T('The trains that run, in your game.'),
        value = State.trains,
        change = function(enabled)
            State.trains = enabled == true
            SetRandomTrains(State.trains)
            return State.trains and T('The trains run.') or T('No new trains.')
        end,
    }
    items[#items + 1] = {
        type = 'checkbox',
        label = T('Boats'),
        description = T('The boats on the water, in your game.'),
        value = State.boats,
        change = function(enabled)
            State.boats = enabled == true
            SetRandomBoats(State.boats)
            return State.boats and T('The boats sail.') or T('No new boats.')
        end,
    }
    return { title = T('Population'), subtitle = T('World'), items = items }
end

Levels.world = function()
    return {
        title = T('World'),
        items = {
            {
                type = 'slider',
                label = T('Time'),
                description = T('The time of the whole server: ← → moves it forward or back.'),
                min = 0,
                max = 23,
                step = 1,
                value = GetClockHours(),
                change = function(value)
                    local h = math.floor(tonumber(value) or 12) % 24
                    TriggerServerEvent('macca-admin-menu:world', 'hour', h)
                    Refresh(400)
                    return T('It is %d:00 for everyone.'):format(h)
                end,
            },
            {
                type = 'list',
                label = T('Weather'),
                description = T('The weather of the whole server; it changes in about fifteen seconds.'),
                options = OPTIONS,
                value = weather_now(),
                change = function(slot)
                    local m = WEATHERS[tonumber(slot) or 0]
                    if not m then error(T('unknown weather: %s'):format(tostring(slot))) end
                    TriggerServerEvent('macca-admin-menu:world', 'weather', m.name)
                    asked, asked_at = tonumber(slot), GetGameTimer()
                    return T('Weather: %s.'):format(m.label)
                end,
            },
            {
                label = T('Population'),
                description = T('The traffic, the parked cars, the passers-by; the police, the trains, the boats.'),
                submenu = 'population',
            },
        },
    }
end
