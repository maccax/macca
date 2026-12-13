-- Authors : Macca
-- Date    : 2026-12-06
-- Desc    : les armes : une seule à la fois, choisie par catégorie, avec son nom

-- L'ordre des catégories du catalogue (crates\macca-resources\donnees\armes.tsv) dans le menu ; une catégorie qui
-- n'y est pas vient à la fin.
local ORDER = {
    'Pistolets', 'Revolvers', 'Pistolets spéciaux', 'Mitraillettes', 'Fusils d’assaut', 'Fusils tactiques',
    'Fusils à pompe et de chasse', 'Fusils de précision', 'Armes lourdes', 'Armes de jet', 'Armes blanches', 'Outils',
    'Matériel de sport', 'Fusils sous-marins',
}
local TITLES = { all = 'Toutes les armes', favorites = 'Favoris', recents = 'Récentes' }

-- Le nom technique sans son préfixe commun.
local function technical_name(m)
    return (m.model:gsub('^weaponspec_', ''))
end

local function weapons(what)
    local list = {}
    if what == 'recents' then
        local by_hash = {}
        for _, m in ipairs(Catalog('weapons')) do by_hash[tostring(m.hash)] = m end
        for _, h in ipairs(Recents.list('weapon')) do
            if by_hash[h] then list[#list + 1] = by_hash[h] end
        end
        return list
    end
    for _, m in ipairs(Catalog('weapons')) do
        if what == 'all' or m.category == what or (what == 'favorites' and Favorites.has('weapon:' .. m.hash)) then
            list[#list + 1] = m
        end
    end
    table.sort(list, function(a, b)
        if a.label ~= b.label then return a.label:lower() < b.label:lower() end
        return a.model < b.model
    end)
    return list
end

-- « Toutes les armes » d'un coup est retiré : avec les 109 armes du catalogue, le personnage ne
-- sait plus laquelle porter et rejoue ses animations en boucle. Une arme se donne une à la fois.
Levels.weapons = function()
    return {
        title = 'Armes',
        items = {
            {
                label = 'Choisir une arme',
                description = 'Une seule arme, par catégorie, avec son nom. Tab pour chercher, F pour vos favoris.',
                submenu = 'weapon_categories',
            },
            { label = 'Munitions infinies', description = 'Ne jamais manquer de munitions.', locked = 'bientôt' },
            { label = 'Sans rechargement', description = 'Tirer sans recharger.', locked = 'bientôt' },
        },
    }
end

Levels.weapon_categories = function()
    local counts = {}
    for _, m in ipairs(Catalog('weapons')) do counts[m.category] = (counts[m.category] or 0) + 1 end
    local items = {
        {
            label = 'Favoris',
            trailing = tostring(#Favorites.list('weapon:')),
            description = 'Les armes marquées d’une étoile (F sur une arme).',
            submenu = 'weapon_list:favorites',
        },
        {
            label = 'Récentes',
            trailing = tostring(#Recents.list('weapon')),
            description = 'Les dernières que vous avez prises.',
            submenu = 'weapon_list:recents',
        },
        {
            label = 'Toutes',
            trailing = tostring(#Catalog('weapons')),
            description = 'La liste entière : Tab pour chercher par nom.',
            submenu = 'weapon_list:all',
        },
        { type = 'separator', label = 'Par catégorie' },
    }
    local seen = {}
    for _, c in ipairs(ORDER) do
        if counts[c] then
            items[#items + 1] = { label = c, trailing = tostring(counts[c]), submenu = 'weapon_list:' .. c }
            seen[c] = true
        end
    end
    for c, n in pairs(counts) do
        if not seen[c] then items[#items + 1] = { label = c, trailing = tostring(n), submenu = 'weapon_list:' .. c } end
    end
    return { title = 'Choisir une arme', subtitle = 'Armes', items = items }
end

Levels.weapon_list = function(what)
    local items = {}
    for _, m in ipairs(weapons(what)) do
        items[#items + 1] = {
            label = m.label ~= '' and m.label or technical_name(m),
            trailing = technical_name(m),
            keywords = m.category,
            favorite = 'weapon:' .. m.hash,
            description = ('%s · %s'):format(m.category, m.model),
            action = function()
                GiveWeaponToPed(PlayerPedId(), m.hash, 250, false, true)
                return ('« %s » arrive.'):format(m.label ~= '' and m.label or technical_name(m))
            end,
        }
    end
    if #items == 0 then
        local empty_label = what == 'favorites' and 'Aucun favori : F sur une arme pour l’ajouter' or 'Rien pour l’instant'
        items[1] = { label = empty_label, disabled = true }
    end
    return { title = TITLES[what] or what, subtitle = 'Armes', items = items }
end
