-- Authors : Macca
-- Date    : 2026-12-06
-- Desc    : les véhicules : faire apparaître, par famille et par leurs noms, puis ranger

-- Les familles du menu, faites des catégories du catalogue (GetModelCatalog) : moins de choix, plus parlants. Une catégorie qui n'est dans aucune va dans Divers.
local FAMILIES = {
    { id = 'cars', label = 'Voitures', categories = { 'voiture' } },
    { id = 'two-wheelers', label = 'Deux-roues', categories = { 'moto', 'scooter', 'vélo', 'quad', 'trottinette électrique' } },
    { id = 'utility', label = 'Utilitaires et camions',
      categories = { 'fourgon', 'camion', 'utilitaire', 'bus', 'engin de chantier', 'engin agricole', 'engin industriel' } },
    { id = 'emergency', label = 'Secours et blindés', categories = { 'ambulance', 'fourgon blindé' } },
    { id = 'military', label = 'Militaires', categories = { 'véhicule militaire', 'transport blindé', 'char' } },
    { id = 'boats', label = 'Bateaux', categories = { 'bateau', 'moto nautique', 'flotteur' } },
    { id = 'aircraft', label = 'Avions et hélicoptères', categories = { 'avion', 'hélicoptère', 'aéronef' } },
    { id = 'trains', label = 'Trains', categories = { 'train' } },
    { id = 'trailers', label = 'Remorques', categories = { 'remorque' } },
}
local MISC = { id = 'misc', label = 'Divers' }

local family_of = {}
for _, f in ipairs(FAMILIES) do
    for _, c in ipairs(f.categories) do family_of[c] = f.id end
end

local TITLES = { all = 'Tous les véhicules', favorites = 'Favoris', recents = 'Récents', misc = MISC.label }
for _, f in ipairs(FAMILIES) do TITLES[f.id] = f.label end

-- Le nom à montrer : le nom français, sinon le nom technique.
local function name(m)
    return m.label ~= '' and m.label or m.model
end

-- Chaque véhicule apparu est supprimé une fois, puis oublié. Le jeu garde celui où le joueur est assis.
local function clear_spawned()
    if #Spawned == 0 then return 'Aucun véhicule à ranger.' end
    for _, v in ipairs(Spawned) do DeleteEntity(v) end
    Spawned = {}
    return 'Véhicules rangés (celui où vous êtes assis reste).'
end

-- Le véhicule que le joueur conduit, s'il en conduit un (jamais celui d'un autre : on n'y est que passager).
local function driven(ped)
    local v = GetVehiclePedIsUsing(ped)
    if v == 0 or GetEntityType(v) ~= 2 or GetPedInVehicleSeat(v, -1) ~= ped then return nil end
    return v
end

-- Le véhicule `m`, puis le joueur au volant. À pied : à cinq mètres devant lui, tourné comme lui. Au volant, ou s'il en remplace un (`instead`) : à la place de
-- l'ancien ; créé au-dessus, le joueur y passe, l'ancien est supprimé, puis le nouveau prend sa place et son cap.
function Spawn(m, instead)
    local ped = PlayerPedId()
    local old = instead or driven(ped)
    local p, heading = GetEntityCoords(old or ped), GetEntityHeading(old or ped)
    RequestModel(m.hash)
    local deadline = GetGameTimer() + 8000
    while not HasModelLoaded(m.hash) do
        if GetGameTimer() > deadline then
            return Announce(('« %s » ne se charge pas.'):format(name(m)), true)
        end
        Wait(0)
    end
    local x, y, z = p.x - math.sin(math.rad(heading)) * 5.0, p.y + math.cos(math.rad(heading)) * 5.0, p.z + 0.5
    if old then x, y, z = p.x, p.y, p.z + 6.0 end
    local v = CreateVehicle(m.hash, x, y, z, heading, true, false)
    if v == 0 then
        return Announce(('« %s » n’a pas pu apparaître (voir la console F8).'):format(name(m)), true)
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
    Announce(('« %s » est là.'):format(name(m)))
end

-- Les véhicules d'une famille, ou 'tous', 'favoris', 'recents' ; triés par nom (les récents : le dernier d'abord).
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
        local f = family_of[m.category] or MISC.id
        if what == 'all' or f == what or (what == 'favorites' and Favorites.has('vehicle:' .. m.hash)) then
            list[#list + 1] = m
        end
    end
    table.sort(list, function(a, b) return name(a):lower() < name(b):lower() end)
    return list
end

Levels.vehicles = function()
    return {
        title = 'Véhicules',
        items = {
            {
                label = 'Faire apparaître',
                description = 'Les véhicules du jeu, par famille, avec leurs noms. Tab pour chercher, F pour vos favoris.',
                submenu = 'vehicle_families',
            },
            {
                label = 'Ma voiture',
                description = 'Celle où vous êtes, ou la dernière apparue : la réparer, l’ouvrir, la peindre, la rendre indestructible.',
                submenu = 'my_car',
            },
            {
                label = 'Ranger',
                description = 'Supprimer les véhicules que vous avez fait apparaître (celui où vous êtes assis reste).',
                action = clear_spawned,
            },
        },
    }
end

Levels.vehicle_families = function()
    local counts = {}
    for _, m in ipairs(Catalog('vehicles')) do
        local f = family_of[m.category] or MISC.id
        counts[f] = (counts[f] or 0) + 1
    end
    local items = {
        {
            label = 'Favoris',
            trailing = tostring(#Favorites.list('vehicle:')),
            description = 'Les véhicules marqués d’une étoile (F sur un véhicule).',
            submenu = 'vehicle_list:favorites',
        },
        {
            label = 'Récents',
            trailing = tostring(#Recents.list('vehicle')),
            description = 'Les derniers que vous avez fait apparaître.',
            submenu = 'vehicle_list:recents',
        },
        {
            label = 'Tous les véhicules',
            trailing = tostring(#Catalog('vehicles')),
            description = 'La liste entière : Tab pour chercher par nom.',
            submenu = 'vehicle_list:all',
        },
        { type = 'separator', label = 'Par famille' },
    }
    for _, f in ipairs(FAMILIES) do
        if counts[f.id] then
            items[#items + 1] = { label = f.label, trailing = tostring(counts[f.id]), submenu = 'vehicle_list:' .. f.id }
        end
    end
    if counts[MISC.id] then
        items[#items + 1] = { label = MISC.label, trailing = tostring(counts[MISC.id]), submenu = 'vehicle_list:misc' }
    end
    return { title = 'Faire apparaître', subtitle = 'Véhicules', items = items }
end

Levels.vehicle_list = function(what)
    local items = {}
    for _, m in ipairs(vehicles(what)) do
        items[#items + 1] = {
            label = name(m),
            trailing = m.label ~= '' and m.model or nil,
            keywords = m.model .. ' ' .. m.category,
            favorite = 'vehicle:' .. m.hash,
            description = ('%s · modèle %s'):format(m.category, m.model),
            action = function()
                CreateThread(function() Spawn(m) end)
                return ('« %s » arrive…'):format(name(m))
            end,
        }
    end
    if #items == 0 then
        local empty_label = what == 'favorites' and 'Aucun favori : F sur un véhicule pour l’ajouter' or 'Rien pour l’instant'
        items[1] = { label = empty_label, disabled = true }
    end
    return { title = TITLES[what] or 'Véhicules', subtitle = 'Véhicules', items = items }
end
