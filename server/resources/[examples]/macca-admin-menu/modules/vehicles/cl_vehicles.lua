-- Authors : Macca
-- Date    : 2026-12-06
-- Desc    : the vehicles: spawn one, by family and by name, then put it away

-- The families of the catalog (GetModelCatalog), in the order of the menu, then the name of each category.
local FAMILIES = {
    { id = 'cars', label = T('Cars') },
    { id = 'two_wheels', label = T('Motorcycles and bicycles') },
    { id = 'boats', label = T('Boats') },
    { id = 'aircraft', label = T('Planes and helicopters') },
    { id = 'work', label = T('Work vehicles and trailers') },
    { id = 'services', label = T('Services and emergency') },
    { id = 'trains', label = T('Trains') },
}
local KINDS = {
    sedan = T('Sedan'), suv = T('SUV'), pickup = T('Pickup'), muscle = T('Muscle car'), coupe = T('Coupe'), sport = T('Sports car'),
    sport_classic = T('Sports classic'), super = T('Super car'), off_road = T('Off-road'), compact = T('Compact'), motorcycle = T('Motorcycle'), cycle = T('Bicycle'),
    boat = T('Boat'), plane = T('Plane'), helicopter = T('Helicopter'), van = T('Van'), commercial = T('Commercial'), industrial = T('Industrial'),
    utility = T('Utility or trailer'), service = T('Service'), emergency = T('Emergency'), military = T('Military'), rail = T('Train'),
}
local TITLES = { all = T('All vehicles'), favorites = T('Favorites'), recents = T('Recent') }
for _, f in ipairs(FAMILIES) do TITLES[f.id] = f.label end

-- The name to show: the one of the game, in the language of the player; else the technical name.
local function name(m)
    return m.label ~= '' and m.label or m.model
end

-- Each vehicle spawned is deleted once, then forgotten. The game keeps the one the player sits in.
local function clear_spawned()
    if #Spawned == 0 then return T('No vehicle to put away.') end
    for _, v in ipairs(Spawned) do DeleteEntity(v) end
    Spawned = {}
    return T('Vehicles put away (the one you sit in stays).')
end

-- The vehicle the player drives, if any (never someone else's: there you are only a passenger).
local function driven(ped)
    local v = GetVehiclePedIsUsing(ped)
    if v == 0 or GetEntityType(v) ~= 2 or GetPedInVehicleSeat(v, -1) ~= ped then return nil end
    return v
end

-- The vehicle `m`, then the player at the wheel. On foot: five metres ahead, facing the same way. At the wheel, or when it replaces one (`instead`): in the place of
-- the old one; it is made above, the player moves into it, the old one is deleted, then the new one takes its place and its heading.
function Spawn(m, instead)
    local ped = PlayerPedId()
    local old = instead or driven(ped)
    local p, heading = GetEntityCoords(old or ped), GetEntityHeading(old or ped)
    RequestModel(m.hash)
    local deadline = GetGameTimer() + 8000
    while not HasModelLoaded(m.hash) do
        if GetGameTimer() > deadline then
            return Announce(T('"%s" does not load.'):format(name(m)), true)
        end
        Wait(0)
    end
    local x, y, z = p.x - math.sin(math.rad(heading)) * 5.0, p.y + math.cos(math.rad(heading)) * 5.0, p.z + 0.5
    if old then x, y, z = p.x, p.y, p.z + 6.0 end
    local v = CreateVehicle(m.hash, x, y, z, heading, true, false)
    if v == 0 then
        return Announce(T('"%s" could not appear (see the F8 console).'):format(name(m)), true)
    end
    TaskWarpPedIntoVehicle(ped, v, -1)
    if old then
        DeleteEntity(old)
        for i = #Spawned, 1, -1 do
            if Spawned[i] == old then table.remove(Spawned, i) end
        end
        SetEntityCoordsNoOffset(v, p, false, false, false, 0.0)
        SetEntityHeading(v, heading)
        SetVehicleOnGroundProperly(v)
    end
    Spawned[#Spawned + 1] = v
    if State.indestructible then SetIndestructible(v, true) end
    Recents.add('vehicle', m.hash)
    Announce(T('"%s" is here.'):format(name(m)))
end

-- The vehicles of a family, or 'all', 'favorites', 'recents'; sorted by name (the recent ones: the last one first).
local function vehicles(what)
    local list = {}
    if what == 'recents' then
        local by_hash = {}
        for _, m in ipairs(Catalog('vehicles')) do by_hash[tostring(m.hash)] = m end
        for _, h in ipairs(Recents.list('vehicle')) do
            if by_hash[h] then list[#list + 1] = by_hash[h] end
        end
        return list
    end
    for _, m in ipairs(Catalog('vehicles')) do
        if what == 'all' or m.family == what or (what == 'favorites' and Favorites.has('vehicle:' .. m.hash)) then
            list[#list + 1] = m
        end
    end
    table.sort(list, function(a, b) return name(a):lower() < name(b):lower() end)
    return list
end

Levels.vehicles = function()
    return {
        title = T('Vehicles'),
        items = {
            {
                label = T('Spawn'),
                description = T('The vehicles of the game, by family, with their names. Tab to search, F for your favorites.'),
                submenu = 'vehicle_families',
            },
            {
                label = T('My car'),
                description = T('The one you are in, or the last one spawned: repair it, open it, paint it, make it indestructible.'),
                submenu = 'my_car',
            },
            {
                label = T('Put away'),
                description = T('Delete the vehicles you spawned (the one you sit in stays).'),
                action = clear_spawned,
            },
        },
    }
end

Levels.vehicle_families = function()
    local counts = {}
    for _, m in ipairs(Catalog('vehicles')) do
        counts[m.family] = (counts[m.family] or 0) + 1
    end
    local items = {
        {
            label = T('Favorites'),
            trailing = tostring(#Favorites.list('vehicle:')),
            description = T('The vehicles marked with a star (F on a vehicle).'),
            submenu = 'vehicle_list:favorites',
        },
        {
            label = T('Recent'),
            trailing = tostring(#Recents.list('vehicle')),
            description = T('The last ones you spawned.'),
            submenu = 'vehicle_list:recents',
        },
        {
            label = T('All vehicles'),
            trailing = tostring(#Catalog('vehicles')),
            description = T('The whole list: Tab to search by name.'),
            submenu = 'vehicle_list:all',
        },
        { type = 'separator', label = T('By family') },
    }
    for _, f in ipairs(FAMILIES) do
        if counts[f.id] then
            items[#items + 1] = { label = f.label, trailing = tostring(counts[f.id]), submenu = 'vehicle_list:' .. f.id }
        end
    end
    return { title = T('Spawn'), subtitle = T('Vehicles'), items = items }
end

Levels.vehicle_list = function(what)
    local items = {}
    for _, m in ipairs(vehicles(what)) do
        local kind = KINDS[m.category] or m.category
        items[#items + 1] = {
            label = name(m),
            trailing = m.label ~= '' and m.model or nil,
            keywords = m.model .. ' ' .. kind,
            favorite = 'vehicle:' .. m.hash,
            description = T('%s · model %s'):format(kind, m.model),
            action = function()
                CreateThread(function() Spawn(m) end)
                return T('"%s" is coming…'):format(name(m))
            end,
        }
    end
    if #items == 0 then
        local empty_label = what == 'favorites' and T('No favorite: F on a vehicle adds it') or T('Nothing yet')
        items[1] = { label = empty_label, disabled = true }
    end
    return { title = TITLES[what] or T('Vehicles'), subtitle = T('Vehicles'), items = items }
end
