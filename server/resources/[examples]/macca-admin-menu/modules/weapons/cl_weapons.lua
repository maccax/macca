-- Authors : Macca
-- Date    : 2026-12-06
-- Desc    : les armes : une à la fois, nue ou habillée ; les munitions

-- L'ordre des catégories du catalogue (GetModelCatalog) dans le menu ; une catégorie qui n'y est pas vient à la fin.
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

local ROUNDS = 250

-- Une arme à la fois, en main ; `pieces` : son habillage. Toutes d'un coup, le personnage ne sait plus laquelle porter.
local function give(weapon, pieces)
    local ped = PlayerPedId()
    -- Nue, elle remplace aussi celle qu'il a peut-être habillée.
    if not pieces then RemoveWeaponFromPed(ped, weapon) end
    GiveWeaponToPed(ped, weapon, ROUNDS, false, true, pieces)
    Recents.add('weapon', weapon)
end

State.infinite_ammo = false
State.no_reload = false

local function weapon_name(m)
    return m.label ~= '' and m.label or technical_name(m)
end

Levels.weapons = function()
    return {
        title = 'Armes',
        items = {
            {
                label = 'Choisir une arme',
                description = 'Par catégorie, avec son nom. Tab pour chercher, F pour vos favoris.',
                submenu = 'weapon_categories',
            },
            {
                label = 'Armes habillées',
                description = 'Comme les portent les personnages, les gangs et la police du jeu : viseur, crosse, finition…',
                submenu = 'dressed_weapons',
            },
            {
                type = 'checkbox',
                label = 'Munitions infinies',
                description = 'Vous ne manquez jamais de munitions.',
                value = State.infinite_ammo,
                change = function(enabled)
                    State.infinite_ammo = enabled == true
                    SetPedInfiniteAmmoAllWeapons(PlayerPedId(), State.infinite_ammo)
                    Keep('infinite_ammo', State.infinite_ammo and function(ped) SetPedInfiniteAmmoAllWeapons(ped, true) end or nil)
                    return State.infinite_ammo and 'Munitions infinies.' or 'Vos munitions se comptent de nouveau.'
                end,
            },
            {
                type = 'checkbox',
                label = 'Sans rechargement',
                description = 'Le chargeur ne se vide pas.',
                value = State.no_reload,
                change = function(enabled)
                    State.no_reload = enabled == true
                    SetPedInfiniteAmmoClip(PlayerPedId(), State.no_reload)
                    Keep('no_reload', State.no_reload and function(ped) SetPedInfiniteAmmoClip(ped, true) end or nil)
                    return State.no_reload and 'Plus besoin de recharger.' or 'Il faut de nouveau recharger.'
                end,
            },
            {
                label = 'Rendre vos armes',
                description = 'Toutes, en main ou rangées. Les munitions restent.',
                action = function()
                    RemoveAllPedWeapons(PlayerPedId())
                    return 'Vous n’avez plus d’arme.'
                end,
            },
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
            label = weapon_name(m),
            trailing = technical_name(m),
            keywords = m.category,
            favorite = 'weapon:' .. m.hash,
            description = ('%s · %s'):format(m.category, m.model),
            action = function()
                give(m.hash)
                return ('« %s » arrive.'):format(weapon_name(m))
            end,
        }
    end
    if #items == 0 then
        local empty_label = what == 'favorites' and 'Aucun favori : F sur une arme pour l’ajouter' or 'Rien pour l’instant'
        items[1] = { label = empty_label, disabled = true }
    end
    return { title = TITLES[what] or what, subtitle = 'Armes', items = items }
end

-- ── Les armes habillées ──────────────────────────────────────────────────────

-- D'où vient un habillage, d'après son nom ; ce qui n'est pas ici se montre tel quel.
local ORIGINS = {
    { '_character_', 'Personnage' }, { '_ambient_', 'Rue' }, { '_mission_', 'Mission' }, { '_shop_', 'Boutique' }, { '_brand_', 'Marque' },
}
local WHO = {
    law = 'Police', dirtycop = 'Policier véreux', military = 'Armée', cashcity = 'Cash City', generic = 'Passant', prisontower = 'Mirador', pawn = 'Prêteur sur gages',
}

local function preset_name(preset)
    for _, origin in ipairs(ORIGINS) do
        local _, finish = preset:find(origin[1], 1, true)
        if finish then
            local who, number = preset:sub(finish + 1):match('^(.-)_(%d+)$')
            who = who or preset:sub(finish + 1)
            who = WHO[who] or (who:sub(1, 1):upper() .. who:sub(2):gsub('_', ' '))
            return number and ('%s %d'):format(who, tonumber(number)) or who, origin[2]
        end
    end
    return preset:find('standard', 1, true) and 'Série' or (preset:gsub('_', ' ')), 'Jeu'
end

Levels.dressed_weapons = function()
    local items = {}
    for _, m in ipairs(weapons('all')) do
        local presets = Presets[m.model]
        if presets then
            items[#items + 1] = { label = weapon_name(m), trailing = tostring(#presets), description = m.category, keywords = m.model, submenu = 'dressed_weapon:' .. m.model }
        end
    end
    return { title = 'Armes habillées', subtitle = 'Armes', items = items }
end

Levels.dressed_weapon = function(model)
    local items, title, hash = {}, model, nil
    for _, m in ipairs(Catalog('weapons')) do if m.model == model then title, hash = weapon_name(m), m.hash end end
    for _, preset in ipairs(Presets[model] or {}) do
        local label, origin = preset_name(preset)
        items[#items + 1] = {
            label = label,
            trailing = origin,
            keywords = preset,
            description = 'weaponpreset_' .. preset,
            action = function()
                give(hash, GetWeaponPresetComponents('weaponpreset_' .. preset))
                return ('« %s » arrive.'):format(title)
            end,
        }
    end
    return { title = title, subtitle = 'Armes habillées', items = items }
end
