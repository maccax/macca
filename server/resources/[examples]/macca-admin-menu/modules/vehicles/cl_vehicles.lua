-- Authors : Macca
-- Date    : 2026-12-06
-- Desc    : les véhicules : faire apparaître (par famille, avec leurs noms), votre voiture, vos véhicules

-- Les familles du menu, faites des catégories du catalogue (crates\macca-resources\donnees\vehicules.tsv) : moins
-- de choix, plus parlants. Une catégorie qui n'est dans aucune va dans Divers.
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

-- Les véhicules que ce menu a fait apparaître, pour « Ranger » (lot 2, 6/12/2026).
local spawned = {}

-- Ranger : chaque véhicule apparu est supprimé une fois, puis oublié. Le jeu laisse en place celui où le joueur est
-- assis (essai du 6/12/2026) ; une ancienne référence n'est jamais redonnée au jeu : sa place peut déjà servir à une
-- autre entité (« Ma voiture » vérifie avant que c'est un véhicule, près du joueur).
local function clear_spawned()
    if #spawned == 0 then return 'Aucun véhicule à ranger.' end
    for _, v in ipairs(spawned) do DeleteEntity(v) end
    spawned = {}
    return 'Véhicules rangés (celui où vous êtes assis reste).'
end

-- « Ma voiture » (0.1.6, 6/12/2026) : le dernier véhicule que ce menu a fait apparaître, encore là et à moins de
-- 150 m. Aucune native prête ne dit encore dans quel véhicule est le joueur : c'est donc celui du menu.
local function my_car()
    local me = GetEntityCoords(PlayerPedId())
    for i = #spawned, 1, -1 do
        local v = spawned[i]
        if GetEntityType(v) == 2 then
            local p = GetEntityCoords(v)
            local dx, dy, dz = p.x - me.x, p.y - me.y, p.z - me.z
            if dx * dx + dy * dy + dz * dz < 150.0 * 150.0 then return v end
        end
    end
end

State.indestructible = false

-- Plus rien ne l'abîme ni ne la casse (natives sûres ou fortes de la table) ; décoché, le jeu reprend la main.
local function set_indestructible(v, enabled)
    SetEntityCanBeDamaged(v, not enabled)
    SetVehicleCanBeVisiblyDamaged(v, not enabled)
    SetVehicleCanBreak(v, not enabled)
    SetVehicleWheelsCanBreak(v, not enabled)
    SetVehicleEngineCanDegrade(v, not enabled)
    SetVehicleHasUnbreakableLights(v, enabled)
    SetVehicleHasStrongAxles(v, enabled)
end

-- Le véhicule que le joueur conduit, s'il en conduit un (jamais celui d'un autre : on n'y est que passager).
local function driven(ped)
    local v = GetVehiclePedIsUsing(ped)
    if v == 0 or GetEntityType(v) ~= 2 or GetPedInVehicleSeat(v, -1) ~= ped then return nil end
    return v
end

-- Le véhicule `m`, puis le joueur au volant (lot 2, 6/12/2026) : son modèle chargé d'abord, puis la tâche du jeu qui le
-- crée (`CreateVehicle`, dans ce fil). Le cap du jeu est en radians. À pied : à cinq mètres devant le joueur, tourné comme
-- lui. Au volant : il remplace sur place celui qu'il conduit ; créé au-dessus, le joueur
-- y passe, l'ancien est supprimé, puis le nouveau prend sa place et son cap. Les récents ne notent qu'un véhicule venu.
function Spawn(m)
    local ped = PlayerPedId()
    local old = driven(ped)
    local p, heading = GetEntityCoords(old or ped), GetEntityHeading(old or ped)
    RequestModel(m.hash)
    local deadline = GetGameTimer() + 8000
    while not HasModelLoaded(m.hash) do
        if GetGameTimer() > deadline then
            return Announce(('« %s » ne se charge pas.'):format(name(m)), true)
        end
        Wait(0)
    end
    local x, y, z = p.x - math.sin(heading) * 5.0, p.y + math.cos(heading) * 5.0, p.z + 0.5
    if old then x, y, z = p.x, p.y, p.z + 6.0 end
    local v = CreateVehicle(m.hash, x, y, z, math.deg(heading), false, false)
    if v == 0 then
        return Announce(('« %s » n’a pas pu apparaître (voir la console F8).'):format(name(m)), true)
    end
    TaskWarpPedIntoVehicle(ped, v, -1)
    if old then
        DeleteEntity(old)
        for i = #spawned, 1, -1 do
            if spawned[i] == old then table.remove(spawned, i) end
        end
        SetEntityCoordsNoOffset(v, p, false, false, false, 0.0)
        SetEntityHeading(v, heading)
        SetVehicleOnGroundProperly(v)
    end
    spawned[#spawned + 1] = v
    if State.indestructible then set_indestructible(v, true) end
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
                description = 'La dernière que vous avez fait apparaître : réparer, la rendre indestructible.',
                submenu = 'my_car',
            },
            { label = 'Mes véhicules', description = 'Ceux de votre garage dans le jeu, à faire venir.', locked = 'bientôt' },
            {
                label = 'Ranger',
                description = 'Supprimer les véhicules que vous avez fait apparaître (celui où vous êtes assis reste).',
                action = clear_spawned,
            },
        },
    }
end

Levels.my_car = function()
    local v = my_car()
    local none = v == nil
    local why = 'Faites d’abord apparaître une voiture (Véhicules, Faire apparaître).'
    return {
        title = 'Ma voiture',
        subtitle = 'Véhicules',
        items = {
            {
                label = 'Réparer',
                description = none and why
                    or 'Le moteur et la carrosserie remis à neuf. Les bosses visibles restent, pour l’instant.',
                disabled = none,
                action = function()
                    local car = my_car()
                    if not car then return why end
                    -- L'état du moteur et de la carrosserie va de 0 à 1 (1 : neuf), pas de 0 à 1 000.
                    SetVehicleEngineHealth(car, 1.0)
                    SetVehicleBodyHealth(car, 1.0)
                    return 'Moteur et carrosserie remis à neuf.'
                end,
            },
            {
                type = 'checkbox',
                label = 'Indestructible',
                description = 'Plus rien ne l’abîme ni ne la casse : vitres, roues, phares, moteur. Vaut aussi pour '
                    .. 'les prochaines voitures qui apparaissent.',
                value = State.indestructible,
                change = function(enabled)
                    State.indestructible = enabled == true
                    local car = my_car()
                    if car then set_indestructible(car, State.indestructible) end
                    return State.indestructible and 'Indestructible.' or 'Elle peut de nouveau s’abîmer.'
                end,
            },
            { type = 'separator', label = 'Bientôt' },
            { label = 'Retourner', description = 'La remettre sur ses roues.', locked = 'bientôt' },
            { label = 'Booster', description = 'Un élan vers l’avant.', locked = 'bientôt' },
            { label = 'Moteur', description = 'L’allumer ou l’éteindre.', locked = 'bientôt' },
            { label = 'Phares', description = 'Les allumer, les éteindre.', locked = 'bientôt' },
            { label = 'Portes', description = 'Les ouvrir, les fermer.', locked = 'bientôt' },
            { label = 'Peinture', description = 'Changer sa couleur.', locked = 'bientôt' },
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
