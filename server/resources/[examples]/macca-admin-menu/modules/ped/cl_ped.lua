-- Authors : Macca
-- Date    : 2026-12-06
-- Desc    : le personnage : devenir n'importe qui, Jason ou Lucia, et revenir à soi

-- Les groupes du catalogue (GetModelCatalog), dans l'ordre du menu. Un personnage dont on ne connaît pas encore le nom s'appelle par son groupe et un
-- numéro (« Civil 0412 »).
local GROUPS = {
    { id = 'histoire', label = 'Histoire', one = 'Personnage' },
    { id = 'service', label = 'Service', one = 'Agent' },
    { id = 'gangs', label = 'Gangs', one = 'Membre de gang' },
    { id = 'passants', label = 'Passants', one = 'Passant' },
    { id = 'civils', label = 'Civils', one = 'Civil' },
    { id = 'animaux', label = 'Animaux', one = 'Animal' },
    { id = 'alliés du joueur', label = 'Alliés', one = 'Allié' },
}
local group_of = {}
for _, g in ipairs(GROUPS) do group_of[g.id] = g end

local TITLES = { all = 'Tous les personnages', favorites = 'Favoris', recents = 'Récents' }
for _, g in ipairs(GROUPS) do TITLES[g.id] = g.label end

-- Les personnages avec leur nom à montrer, calculé une fois (les numéros suivent l'ordre du catalogue).
local peds
local function list()
    if peds then return peds end
    peds = {}
    local numbers = {}
    for _, m in ipairs(Catalog('peds')) do
        local g = group_of[m.category]
        local name = m.label ~= '' and m.label or m.model
        if name == '' then
            numbers[m.category] = (numbers[m.category] or 0) + 1
            name = ('%s %04d'):format(g and g.one or 'Personnage', numbers[m.category])
        end
        -- « Connu » : un nom à montrer (le nom affiché du jeu, comme « Mandy », ou le nom technique).
        peds[#peds + 1] = { model = m, name = name, known = m.label ~= '' or m.model ~= '' }
    end
    return peds
end

-- Ceux d'un groupe, ou 'tous', 'favoris', 'recents' : les noms connus d'abord, par ordre alphabétique.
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
        if what == 'all' or p.model.category == what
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

-- Le personnage d'origine du joueur, gardé pour revenir à lui.
local origin

-- Où est le personnage `ped` : sa place et son cap, et son véhicule avec son siège s'il est assis.
local function spot(ped)
    local v = GetVehiclePedIsUsing(ped)
    if v ~= 0 and GetEntityType(v) == 2 then
        for seat = -1, 15 do
            if GetPedInVehicleSeat(v, seat) == ped then return { vehicle = v, seat = seat } end
        end
    end
    return { position = GetEntityCoords(ped), heading = GetEntityHeading(ped) }
end

-- Le personnage `e` mis exactement là où était l'autre (remplacer sur place, jamais à côté).
local function put(e, at)
    if at.vehicle then
        TaskWarpPedIntoVehicle(e, at.vehicle, at.seat)
    else
        SetEntityCoordsNoOffset(e, at.position, false, false, false, 0.0)
        SetEntityHeading(e, at.heading)
    end
end

-- Le personnage d'origine tenu à l'écart jusqu'au retour : invisible, sans collision, figé là où on l'a quitté.
local function set_aside(e, aside)
    SetEntityVisible(e, not aside)
    SetEntityCollision(e, not aside, not aside, false)
    FreezeEntityPosition(e, aside)
end

-- Devenir le personnage `p` : le jeu le crée à côté du joueur (`CreatePed`, dans ce fil), le joueur en prend le contrôle
-- (`ChangePlayerToPed`), puis il prend la place exacte de l'ancien (ou son siège). Le personnage d'origine est tenu à
-- l'écart pour y revenir ; un personnage quitté qui n'est pas lui est rangé (supprimé).
function Become(p)
    local me = PlayerPedId()
    local at = spot(me)
    local pos = GetEntityCoords(me)
    local heading = GetEntityHeading(me)
    local e = CreatePed(4, p.model.hash, pos.x + math.cos(math.rad(heading)) * 1.5, pos.y + math.sin(math.rad(heading)) * 1.5, pos.z, heading, false, false)
    if e == 0 then
        return Announce(('« %s » n’a pas pu apparaître (voir la console F8).'):format(p.name), true)
    end
    if not ChangePlayerPed(0, e, false, false) then
        return Announce(('Impossible de devenir « %s » (voir la console F8).'):format(p.name), true)
    end
    if origin and me ~= origin then
        DeleteEntity(me)
    else
        set_aside(me, true)
    end
    origin = origin or me
    put(e, at)
    Recents.add('ped', p.model.hash)
    Announce(('Vous êtes « %s ».'):format(p.name))
end

local function go_back()
    if not origin then return 'Vous êtes déjà vous-même.' end
    local left_ped = PlayerPedId()
    local at = spot(left_ped)
    set_aside(origin, false)
    if not ChangePlayerPed(0, origin, false, false) then
        set_aside(origin, true)
        return 'Impossible de revenir à vous (voir la console F8).'
    end
    if left_ped ~= origin then DeleteEntity(left_ped) end
    put(origin, at)
    origin = nil
    return 'Vous êtes de retour (l’autre personnage est rangé).'
end

local HEROES = {
    { name = 'Jason', model = { model = 'player_story000_01', hash = GetHashKey('player_story000_01') } },
    { name = 'Lucia', model = { model = 'player_story000_00', hash = GetHashKey('player_story000_00') } },
}

Levels.ped = function()
    local items = {
        {
            label = 'Changer de personnage',
            description = 'Devenir n’importe quel personnage du jeu, directement, sans repasser par vous. Tab pour chercher.',
            submenu = 'ped_groups',
        },
    }
    for _, p in ipairs(HEROES) do
        items[#items + 1] = {
            label = p.name,
            description = ('Devenir %s.'):format(p.name),
            action = function()
                CreateThread(function() Become(p) end)
                return ('« %s » arrive…'):format(p.name)
            end,
        }
    end
    items[#items + 1] = {
        label = 'Revenir à vous',
        description = origin and 'Reprendre votre personnage d’origine ; celui que vous quittez est rangé.' or 'Vous êtes déjà vous-même.',
        disabled = not origin,
        action = go_back,
    }
    items[#items + 1] = { type = 'separator', label = 'Votre apparence' }
    items[#items + 1] = { label = 'Vêtements', description = 'Vêtements, coiffures, bijoux, maquillage et tatouages, pièce par pièce.', submenu = 'clothes' }
    items[#items + 1] = { label = 'Silhouette', description = 'Votre corpulence et vos muscles.', submenu = 'body' }
    return { title = 'Personnage', items = items }
end

Levels.ped_groups = function()
    local counts, known_count = {}, 0
    for _, p in ipairs(list()) do
        counts[p.model.category] = (counts[p.model.category] or 0) + 1
        if p.known then known_count = known_count + 1 end
    end
    local items = {
        {
            label = 'Favoris',
            trailing = tostring(#Favorites.list('ped:')),
            description = 'Les personnages marqués d’une étoile (F sur un personnage).',
            submenu = 'ped_list:favorites',
        },
        {
            label = 'Récents',
            trailing = tostring(#Recents.list('ped')),
            description = 'Les derniers que vous avez incarnés.',
            submenu = 'ped_list:recents',
        },
        {
            label = 'Tous les personnages',
            trailing = tostring(#list()),
            description = ('La liste entière : %d noms connus, les autres numérotés par groupe. Tab pour chercher.')
                :format(known_count),
            submenu = 'ped_list:all',
        },
        { type = 'separator', label = 'Par groupe' },
    }
    for _, g in ipairs(GROUPS) do
        if counts[g.id] then
            items[#items + 1] = { label = g.label, trailing = tostring(counts[g.id]), submenu = 'ped_list:' .. g.id }
        end
    end
    return { title = 'Changer de personnage', subtitle = 'Personnage', items = items }
end

-- `choose` : ce que fait Entrée, à la place de devenir ce personnage (cl_people.lua).
Levels.ped_list = function(what, choose)
    local items = {}
    for _, p in ipairs(chosen(what)) do
        local m = p.model
        items[#items + 1] = {
            label = p.name,
            trailing = (m.label ~= '' and m.model ~= '') and m.model or nil,
            keywords = m.model .. ' ' .. m.category,
            favorite = 'ped:' .. m.hash,
            description = m.model ~= '' and ('%s · modèle %s'):format(m.category, m.model)
                or ('%s · nom du modèle encore inconnu'):format(m.category),
            action = function()
                if choose then return choose(p) end
                CreateThread(function() Become(p) end)
                return ('« %s » arrive…'):format(p.name)
            end,
        }
    end
    if #items == 0 then
        local empty_label = what == 'favorites' and 'Aucun favori : F sur un personnage pour l’ajouter' or 'Rien pour l’instant'
        items[1] = { label = empty_label, disabled = true }
    end
    return { title = TITLES[what] or 'Personnages', subtitle = 'Changer de personnage', items = items }
end
