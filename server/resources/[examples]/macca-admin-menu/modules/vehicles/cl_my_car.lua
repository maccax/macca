-- Authors : Macca
-- Date    : 2026-12-23
-- Desc    : "My car": the one you sit in, else the last one spawned; repair it, flip it, open it, paint it

-- The vehicles this menu spawned, from the oldest to the latest.
Spawned = {}

State.indestructible = false
-- The headlights chosen, by car: the game does not tell what it was asked.
State.lights = {}

local NEAR = 150.0
local NONE = T('Get into a vehicle, or spawn one.')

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

-- A line that acts on the car: `act(car, value)` returns the message.
local function on_car(act)
    return function(value)
        local car = MyCar()
        if not car then return NONE end
        return act(car, value)
    end
end

-- Nothing scratches it or breaks it any more; unticked, the game takes over again.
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
    -- A wreck can only be half repaired: a new one of the same kind takes its place.
    if IsEntityDead(car) or GetVehicleEngineHealth(car) <= 0.0 then
        for _, m in ipairs(Catalog('vehicles')) do
            if m.hash % 4294967296 == GetEntityModel(car) % 4294967296 then
                CreateThread(function() Spawn(m, car) end)
                return T('It was a wreck: a new one takes its place.')
            end
        end
    end
    ExtinguishEntityFire(car)
    SetVehicleFixed(car)
    -- The state of the engine and of the body goes from 0 to 1.
    SetVehicleEngineHealth(car, 1.0)
    SetVehicleBodyHealth(car, 1.0)
    SetVehicleDirtLevel(car, 0.0)
    return T('As good as new.')
end

local BOOST = 25.0
local LIGHTS = { { label = T('Depending on the time') }, { label = T('Off') }, { label = T('On') } }

Levels.my_car = function()
    local car = MyCar()
    if not car then
        return { title = T('My car'), subtitle = T('Vehicles'), items = { { label = T('No car'), description = NONE, disabled = true } } }
    end
    local seated = GetVehiclePedIsUsing(PlayerPedId()) == car
    return {
        title = T('My car'),
        subtitle = seated and T('The one you sit in') or T('The last one spawned'),
        items = {
            { label = T('Repair'), description = T('As good as new, and washed.'), action = on_car(repair) },
            {
                type = 'checkbox',
                label = T('Indestructible'),
                description = T('Windows, wheels, lights, engine: nothing damages it. Goes for those you will spawn too.'),
                value = State.indestructible,
                change = on_car(function(v, enabled)
                    State.indestructible = enabled == true
                    SetIndestructible(v, State.indestructible)
                    return State.indestructible and T('Nothing damages it anymore.') or T('It can be damaged again.')
                end),
            },
            {
                label = T('Flip over'),
                description = T('Put it back on its wheels.'),
                action = on_car(function(v)
                    SetVehicleOnGroundProperly(v)
                    return T('On its wheels.')
                end),
            },
            {
                label = T('Boost'),
                description = T('A push forward: 90 km/h more.'),
                action = on_car(function(v)
                    SetVehicleForwardSpeed(v, GetEntitySpeed(v) + BOOST)
                    return T('Hold on tight.')
                end),
            },
            {
                type = 'checkbox',
                label = T('Engine'),
                description = T('Turn it on or off.'),
                value = GetIsVehicleEngineRunning(car),
                change = on_car(function(v, enabled)
                    -- Turned off by hand, it does not start again on its own.
                    SetVehicleEngineOn(v, enabled == true, true, enabled ~= true)
                    Refresh(400)
                    return enabled and T('Engine on.') or T('Engine off.')
                end),
            },
            {
                type = 'list',
                label = T('Headlights'),
                description = T('Let the game choose, turn them off or on.'),
                options = LIGHTS,
                value = State.lights[car] or 1,
                change = on_car(function(v, choice)
                    choice = math.max(1, math.min(#LIGHTS, math.floor(tonumber(choice) or 1)))
                    State.lights[v] = choice
                    SetVehicleLights(v, choice - 1)
                    return T('Headlights: %s.'):format(LIGHTS[choice].label:lower())
                end),
            },
            { label = T('Doors'), description = T('Open and close them, one by one or all.'), submenu = 'doors' },
            { label = T('Paint'), description = T('Its colors and its finish.'), submenu = 'paint' },
        },
    }
end

local DOORS = { [0] = T('Front left'), T('Front right'), T('Rear left'), T('Rear right'), T('Hood'), T('Trunk') }
local DOOR_MS = 900

Levels.doors = function()
    local car = MyCar()
    if not car then return Levels.my_car() end
    local items = {
        {
            label = T('Open all'),
            action = on_car(function(v)
                for door = 0, 5 do if GetIsDoorValid(v, door) then SetVehicleDoorOpen(v, door, false, false) end end
                Refresh(DOOR_MS)
                return T('Everything opens.')
            end),
        },
        {
            label = T('Close all'),
            action = on_car(function(v)
                SetVehicleDoorsShut(v, false)
                Refresh(DOOR_MS)
                return T('Everything closes.')
            end),
        },
        { type = 'separator', label = T('One by one') },
    }
    for door = 0, 5 do
        if GetIsDoorValid(car, door) then
            local broken = IsVehicleDoorBroken(car, door)
            local open = not broken and GetVehicleDoorAngleRatio(car, door) > 0.05
            items[#items + 1] = {
                label = DOORS[door],
                trailing = broken and T('torn off') or open and T('open') or T('closed'),
                disabled = broken,
                description = broken and T('Repair the car to get it back.') or open and T('Enter closes it.') or T('Enter opens it.'),
                action = on_car(function(v)
                    if open then SetVehicleDoorShut(v, door, false) else SetVehicleDoorOpen(v, door, false, false) end
                    Refresh(DOOR_MS)
                end),
            }
        end
    end
    return { title = T('Doors'), subtitle = T('My car'), items = items }
end

-- ── The paint ────────────────────────────────────────────────────────────────

-- A coat of paint is a part of the car: its category, by the name the game gives it.
local LAYERS = {
    { category = 'paint1_colour', label = T('Main color') },
    { category = 'paint2_colour', label = T('Second color') },
    -- The rims: the game has no name for this category.
    { category = 0x8AC08784, label = T('Rims') },
}
local FINISHES = {
    { mod = 0x11682522, label = T('Metallic') },
    { mod = 0xFB76CEB1, label = T('Plain') },
    { mod = 0x630AF3E6, label = T('Matte') },
    { mod = 0xE3F888F4, label = T('Worn') },
    { mod = 0xCF8F7112, label = T('Brushed metal') },
    { mod = 0xD7D4FABA, label = T('Chrome') },
}
local TINTS = { T('White'), T('Gray'), T('Black'), T('Red'), T('Orange'), T('Yellow'), T('Green'), T('Blue'), T('Purple'), T('Pink'), T('Brown') }

-- The hue of a colour, and how light it is, from 0 to 1.
local function tint_of(r, g, b)
    r, g, b = r / 255, g / 255, b / 255
    local high, low = math.max(r, g, b), math.min(r, g, b)
    local light, spread = (high + low) / 2, high - low
    if spread < 0.07 or light > 0.93 or light < 0.06 then
        return light > 0.75 and T('White') or light < 0.17 and T('Black') or T('Gray'), light
    end
    local hue
    if high == r then hue = ((g - b) / spread) % 6 elseif high == g then hue = (b - r) / spread + 2 else hue = (r - g) / spread + 4 end
    hue = hue * 60
    if hue < 14 or hue >= 345 then return T('Red'), light end
    if hue < 45 then return (light < 0.38 or spread < 0.3) and T('Brown') or T('Orange'), light end
    if hue < 68 then return T('Yellow'), light end
    if hue < 170 then return T('Green'), light end
    if hue < 252 then return T('Blue'), light end
    if hue < 290 then return T('Purple'), light end
    return T('Pink'), light
end

-- The colours of a coat, by hue, from the lightest to the darkest; read once per model.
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
        return { title = T('Paint'), subtitle = T('My car'), items = { { label = T('Its paint cannot be changed'), disabled = true } } }
    end
    local items = {}
    for i, layer in ipairs(LAYERS) do
        local ok, r, g, b = GetVehicleModColorComponents(GetVehicleMod(car, layer.category))
        items[#items + 1] = {
            label = layer.label,
            swatch = ok and ('#%02x%02x%02x'):format(r, g, b) or nil,
            description = T('Enter shows the shades.'),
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
            label = T('Finish'),
            description = T('That of the main color.'),
            options = finishes,
            value = current,
            change = on_car(function(v, choice)
                local finish = finishes[tonumber(choice) or 0]
                if finish then SetVehicleMod(v, finish.mod) end
                Refresh(150)
            end),
        }
    end
    return { title = T('Paint'), subtitle = T('My car'), items = items }
end

-- A line per hue: left and right go through its shades, on the car.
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
                description = T('← → goes from one shade to the next, from the lightest to the darkest.'),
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
    if #items == 0 then items[1] = { label = T('No color for this car'), disabled = true } end
    return { title = layer.label, subtitle = T('Paint'), items = items }
end
