-- Authors : Macca
-- Date    : 2026-12-06
-- Desc    : the character: become anyone, Jason or Lucia, and come back to yourself

-- The groups of the catalog (GetModelCatalog), in the order of the menu; the animals make a single one. A character whose name is still unknown is called by its
-- group and a number ("Civilian 0412").
local GROUPS = {
    { id = 'story_people', label = T('Story'), one = T('Character') },
    { id = 'at_work', label = T('At work'), one = T('Worker') },
    { id = 'gangs', label = T('Gangs'), one = T('Gang member') },
    { id = 'passers_by', label = T('Passers-by'), one = T('Passer-by') },
    { id = 'civilians', label = T('Civilians'), one = T('Civilian') },
    { id = 'animals', label = T('Animals'), one = T('Animal') },
}
local group_of = {}
for _, g in ipairs(GROUPS) do group_of[g.id] = g end
local function group(m) return m.family == 'animals' and 'animals' or m.category end
local function group_name(m) return group_of[group(m)] and group_of[group(m)].label or m.category end

local TITLES = { all = T('All characters'), favorites = T('Favorites'), recents = T('Recent') }
for _, g in ipairs(GROUPS) do TITLES[g.id] = g.label end

-- The characters with the name to show, worked out once (the numbers follow the order of the catalog).
local peds
local function list()
    if peds then return peds end
    peds = {}
    local numbers = {}
    for _, m in ipairs(Catalog('peds')) do
        local g = group(m)
        local name = m.label ~= '' and m.label or m.model
        if name == '' then
            numbers[g] = (numbers[g] or 0) + 1
            name = ('%s %04d'):format(group_of[g] and group_of[g].one or T('Character'), numbers[g])
        end
        -- "Known": there is a name to show (the one of the game, like "Mandy", or the technical one).
        peds[#peds + 1] = { model = m, name = name, known = m.label ~= '' or m.model ~= '' }
    end
    return peds
end

-- Those of a group, or 'all', 'favorites', 'recents': the known names first, in alphabetical order.
local function chosen(what)
    local t = {}
    if what == 'recents' then
        local by_hash = {}
        for _, p in ipairs(list()) do by_hash[tostring(p.model.hash)] = p end
        for _, h in ipairs(Recents.list('ped')) do
            if by_hash[h] then t[#t + 1] = by_hash[h] end
        end
        return t
    end
    for _, p in ipairs(list()) do
        if what == 'all' or group(p.model) == what
            or (what == 'favorites' and Favorites.has('ped:' .. p.model.hash)) then
            t[#t + 1] = p
        end
    end
    table.sort(t, function(a, b)
        if a.known ~= b.known then return a.known end
        return a.name:lower() < b.name:lower()
    end)
    return t
end

-- The first character of the player, kept to come back to it.
local origin

-- Where `ped` is: its place and its heading, and its vehicle with the seat when it sits in one.
local function spot(ped)
    local v = GetVehiclePedIsUsing(ped)
    if v ~= 0 and GetEntityType(v) == 2 then
        for seat = -1, 15 do
            if GetPedInVehicleSeat(v, seat) == ped then return { vehicle = v, seat = seat } end
        end
    end
    return { position = GetEntityCoords(ped), heading = GetEntityHeading(ped) }
end

-- Puts `e` exactly where the other one was (it takes its place, never next to it).
local function put(e, at)
    if at.vehicle then
        TaskWarpPedIntoVehicle(e, at.vehicle, at.seat)
    else
        SetEntityCoordsNoOffset(e, at.position, false, false, false, 0.0)
        SetEntityHeading(e, at.heading)
    end
end

-- The first character waits aside until you come back: invisible, without collision, frozen where you left it.
local function set_aside(e, aside)
    SetEntityVisible(e, not aside)
    SetEntityCollision(e, not aside, not aside, false)
    FreezeEntityPosition(e, aside)
end

-- Become the character `p`: the game makes it next to the player (`CreatePed`, in this thread), the player takes control of it
-- (`ChangePlayerToPed`), then it takes the exact place of the old one (or its seat). The first character waits
-- aside, to come back to; any other character you leave is deleted.
function Become(p)
    local me = PlayerPedId()
    local at = spot(me)
    local pos = GetEntityCoords(me)
    local heading = GetEntityHeading(me)
    local e = CreatePed(4, p.model.hash, pos.x + math.cos(math.rad(heading)) * 1.5, pos.y + math.sin(math.rad(heading)) * 1.5, pos.z, heading, false, false)
    if e == 0 then
        return Announce(T('"%s" could not appear (see the F8 console).'):format(p.name), true)
    end
    if not ChangePlayerPed(0, e, false, false) then
        return Announce(T('Could not become "%s" (see the F8 console).'):format(p.name), true)
    end
    if origin and me ~= origin then
        DeleteEntity(me)
    else
        set_aside(me, true)
    end
    origin = origin or me
    put(e, at)
    Recents.add('ped', p.model.hash)
    Announce(T('You are "%s".'):format(p.name))
end

local function go_back()
    if not origin then return T('You are already yourself.') end
    local left_ped = PlayerPedId()
    local at = spot(left_ped)
    set_aside(origin, false)
    if not ChangePlayerPed(0, origin, false, false) then
        set_aside(origin, true)
        return T('Could not bring you back (see the F8 console).')
    end
    if left_ped ~= origin then DeleteEntity(left_ped) end
    put(origin, at)
    origin = nil
    return T('You are back (the other character is put away).')
end

local HEROES = {
    { name = 'Jason', model = { model = 'player_story000_01', hash = GetHashKey('player_story000_01') } },
    { name = 'Lucia', model = { model = 'player_story000_00', hash = GetHashKey('player_story000_00') } },
}

Levels.ped = function()
    local items = {
        {
            label = T('Change character'),
            description = T('Become any character of the game, straight away. Tab to search.'),
            submenu = 'ped_groups',
        },
    }
    for _, p in ipairs(HEROES) do
        items[#items + 1] = {
            label = p.name,
            description = T('Become %s.'):format(p.name),
            action = function()
                CreateThread(function() Become(p) end)
                return T('"%s" is coming…'):format(p.name)
            end,
        }
    end
    items[#items + 1] = {
        label = T('Back to yourself'),
        description = origin and T('Take your first character back; the one you leave is put away.') or T('You are already yourself.'),
        disabled = not origin,
        action = go_back,
    }
    items[#items + 1] = { type = 'separator', label = T('Your looks') }
    items[#items + 1] = { label = T('Clothes'), description = T('Clothes, haircuts, jewelry, makeup and tattoos, piece by piece.'), submenu = 'clothes' }
    items[#items + 1] = { label = T('Body shape'), description = T('Your build and your muscles.'), submenu = 'body' }
    return { title = T('Character'), items = items }
end

Levels.ped_groups = function()
    local counts, known_count = {}, 0
    for _, p in ipairs(list()) do
        counts[group(p.model)] = (counts[group(p.model)] or 0) + 1
        if p.known then known_count = known_count + 1 end
    end
    local items = {
        {
            label = T('Favorites'),
            trailing = tostring(#Favorites.list('ped:')),
            description = T('The characters marked with a star (F on a character).'),
            submenu = 'ped_list:favorites',
        },
        {
            label = T('Recent'),
            trailing = tostring(#Recents.list('ped')),
            description = T('The last ones you were.'),
            submenu = 'ped_list:recents',
        },
        {
            label = T('All characters'),
            trailing = tostring(#list()),
            description = (T('The whole list: %d known names, the others numbered by group. Tab to search.'))
                :format(known_count),
            submenu = 'ped_list:all',
        },
        { type = 'separator', label = T('By group') },
    }
    for _, g in ipairs(GROUPS) do
        if counts[g.id] then
            items[#items + 1] = { label = g.label, trailing = tostring(counts[g.id]), submenu = 'ped_list:' .. g.id }
        end
    end
    return { title = T('Change character'), subtitle = T('Character'), items = items }
end

-- `choose`: what Enter does, instead of becoming this character (cl_people.lua).
Levels.ped_list = function(what, choose)
    local items = {}
    for _, p in ipairs(chosen(what)) do
        local m = p.model
        items[#items + 1] = {
            label = p.name,
            trailing = (m.label ~= '' and m.model ~= '') and m.model or nil,
            keywords = m.model .. ' ' .. group_name(m),
            favorite = 'ped:' .. m.hash,
            description = m.model ~= '' and T('%s · model %s'):format(group_name(m), m.model)
                or T('%s · name of the model still unknown'):format(group_name(m)),
            action = function()
                if choose then return choose(p) end
                CreateThread(function() Become(p) end)
                return T('"%s" is coming…'):format(p.name)
            end,
        }
    end
    if #items == 0 then
        local empty_label = what == 'favorites' and T('No favorite: F on a character adds it') or T('Nothing yet')
        items[1] = { label = empty_label, disabled = true }
    end
    return { title = TITLES[what] or T('Characters'), subtitle = T('Change character'), items = items }
end
