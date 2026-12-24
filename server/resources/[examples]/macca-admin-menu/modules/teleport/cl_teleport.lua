-- Authors : Macca
-- Date    : 2026-12-06
-- Desc    : the teleport: forward, up, the places of the map, the saved ones

-- At the wheel the vehicle goes, with everyone inside; on foot or as a passenger, the player alone.
local function traveller()
    local ped = PlayerPedId()
    local v = GetVehiclePedIsUsing(ped)
    return (v ~= 0 and GetEntityType(v) == 2 and GetPedInVehicleSeat(v, -1) == ped) and v or ped
end

function TeleportTo(position, heading)
    local moved = traveller()
    SetEntityCoordsNoOffset(moved, position, false, false, false, 0.0)
    if heading then SetEntityHeading(moved, heading) end
end

-- Far away the ground comes later: held in the air until it is there (ten seconds at most), then put on the closest road at the wheel, on the closest pavement on foot.
local travelling = 0
local function travel(place, position)
    travelling = travelling + 1
    local mine, moved = travelling, traveller()
    CreateThread(function()
        FreezeEntityPosition(moved, true)
        SetEntityCoordsNoOffset(moved, position + vector3(0.0, 0.0, 1.0), false, false, false, 0.0)
        local limit = GetGameTimer() + 10000
        repeat
            RequestCollisionAtCoord(position)
            Wait(0)
            if mine ~= travelling or not DoesEntityExist(moved) then return end
        until HasCollisionLoadedAroundPosition(position) or GetGameTimer() > limit
        local found, there, heading
        if IsEntityAVehicle(moved) then
            found, there, heading = GetClosestVehicleNodeWithHeading(position, 1)
        else
            found, there = GetSafeCoordForPed(position, true, 0)
        end
        -- Too far from the place: the ground under it is better.
        if not found or #(there - position) > 80.0 then
            local ground, z = GetGroundZAndNormalFor3dCoord(position + vector3(0.0, 0.0, 2.0))
            there, heading = vector3(position.x, position.y, ground and z or position.z), nil
        end
        TeleportTo(there + vector3(0.0, 0.0, 1.0), heading)
        Wait(100)
        FreezeEntityPosition(moved, false)
        ActivatePhysics(moved)
        Announce(T('Here you are: %s.'):format(place))
    end)
    return T('To %s…'):format(place)
end

-- The named places of the map (GetPlaceCatalog), in the order of the menu.
local CATEGORIES = {
    { id = 'shops', label = T('Shops') },
    { id = 'food', label = T('Food and drinks') },
    { id = 'cars', label = T('Garages and car shops') },
    { id = 'boats', label = T('Boats and marinas') },
    { id = 'travel', label = T('Airports and stations') },
    { id = 'public', label = T('Public services and banks') },
    { id = 'leisure', label = T('Leisure') },
    { id = 'nature', label = T('Farms, parks and nature') },
    { id = 'jumps', label = T('Stunt jumps') },
    { id = 'work', label = T('Offices and industry') },
    { id = 'homes', label = T('Homes and hotels') },
    { id = 'regions', label = T('Regions') },
    { id = 'streets', label = T('Streets') },
    { id = 'others', label = T('Elsewhere') },
}
local category_of, by_name, places = {}, {}, nil
for _, c in ipairs(CATEGORIES) do category_of[c.id] = c.label end
local function all_places()
    if places then return places end
    places = GetPlaceCatalog()
    table.sort(places, function(a, b) return a.label:lower() < b.label:lower() end)
    for _, p in ipairs(places) do by_name[p.name] = p end
    return places
end
local function distance(position)
    local metres = #(GetEntityCoords(PlayerPedId()) - position)
    return metres < 1000 and ('%d m'):format(metres) or ('%.1f km'):format(metres / 1000)
end
-- One line for a place: there at once, or its branches when it has several.
local function line(place)
    local several = #place.spots > 1
    return {
        label = place.label,
        description = several and T('It has several addresses: choose one.') or category_of[place.category] or '',
        trailing = several and T('%d addresses'):format(#place.spots) or distance(place.coords),
        favorite = 'place:' .. place.name,
        keywords = place.name,
        submenu = several and 'place_spots:' .. place.name or nil,
        action = not several and function() return travel(place.label, place.coords) end or nil,
    }
end

Levels.places = function(category)
    local items = {}
    if category then
        for _, p in ipairs(all_places()) do
            if category == 'all' or p.category == category or category == 'favorites' and Favorites.has('place:' .. p.name) then items[#items + 1] = line(p) end
        end
        if #items == 0 then items[1] = { label = T('None yet'), description = T('F on a place marks it with a star.'), disabled = true } end
        return { title = category == 'all' and T('All places') or category == 'favorites' and T('Favorites') or category_of[category] or category, items = items }
    end
    local counts = {}
    for _, p in ipairs(all_places()) do counts[p.category] = (counts[p.category] or 0) + 1 end
    items[1] = { label = T('Favorites'), trailing = tostring(#Favorites.list('place:')), description = T('The places marked with a star (F on a place).'), submenu = 'places:favorites' }
    items[2] = { label = T('All places'), trailing = tostring(#places), description = T('By name. Tab to search.'), submenu = 'places:all' }
    items[3] = { type = 'separator', label = T('By kind') }
    for _, c in ipairs(CATEGORIES) do
        if counts[c.id] then items[#items + 1] = { label = c.label, trailing = tostring(counts[c.id]), submenu = 'places:' .. c.id } end
    end
    return { title = T('Places of the map'), items = items }
end

-- The addresses of one place, the closest first.
Levels.place_spots = function(name)
    all_places()
    local place, items = by_name[name], {}
    if not place then return { title = T('Places of the map'), items = items } end
    local me, spots = GetEntityCoords(PlayerPedId()), { table.unpack(place.spots) }
    table.sort(spots, function(a, b) return #(a - me) < #(b - me) end)
    for i, spot in ipairs(spots) do
        items[i] = { label = ('%s %d'):format(place.label, i), trailing = distance(spot), action = function() return travel(place.label, spot) end }
    end
    return { title = place.label, items = items }
end

Levels.teleport = function()
    local items = {
        {
            label = T('Move forward %d m'):format(Config.forward),
            description = T('Straight ahead.'),
            action = function()
                local ped = PlayerPedId()
                local p = GetEntityCoords(ped)
                -- Heading 0 looks north (+y) and turns towards the west: ahead is (-sin, cos).
                local heading = math.rad(GetEntityHeading(ped))
                TeleportTo(vector3(p.x - math.sin(heading) * Config.forward, p.y + math.cos(heading) * Config.forward, p.z))
                return T('You move forward %d m.'):format(Config.forward)
            end,
        },
        {
            label = T('Move up %d m'):format(Config.up),
            description = T('Straight up.'),
            action = function()
                local p = GetEntityCoords(PlayerPedId())
                TeleportTo(vector3(p.x, p.y, p.z + Config.up))
                return T('You move up %d m.'):format(Config.up)
            end,
        },
        {
            label = T('Places of the map'),
            description = T('Shops, banks, garages, restaurants, homes, by their name. Tab to search.'),
            submenu = 'places',
        },
        { type = 'separator', label = T('Saved places') },
    }
    for slot = 1, Config.places do
        items[#items + 1] = {
            label = T('Place %d'):format(slot),
            description = Places[slot] and T('Go there, or save your position there.') or T('Empty slot: save your position there.'),
            trailing = Places[slot] and T('saved') or T('empty'),
            submenu = 'place:' .. slot,
        }
    end
    return { title = T('Teleport'), items = items }
end

-- A place: go there, or save your position in it.
Levels.place = function(argument)
    local slot = tonumber(argument) or 1
    local place = Places[slot]
    return {
        title = T('Place %d'):format(slot),
        subtitle = place and T('saved') or T('empty'),
        items = {
            {
                label = T('Go there'),
                description = place and T('You are placed there, facing the way you did when you saved it.') or T('The slot is empty.'),
                disabled = not place,
                action = function()
                    TeleportTo(vector3(place.x, place.y, place.z), place.heading)
                    return T('You are at %s.'):format(place.name)
                end,
            },
            {
                label = T('Save my position here'),
                description = T('Your position and your heading right now, kept by the server.'),
                action = function()
                    local ped = PlayerPedId()
                    local p = GetEntityCoords(ped)
                    local new_place = { name = T('Place %d'):format(slot), x = p.x, y = p.y, z = p.z, heading = GetEntityHeading(ped) }
                    Places[slot] = new_place
                    TriggerServerEvent('macca-admin-menu:places:save', slot, new_place)
                    return T('Place %d saved.'):format(slot)
                end,
            },
        },
    }
end
