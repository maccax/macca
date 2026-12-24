-- Authors : Macca
-- Date    : 2026-12-06
-- Desc    : the weapons: one at a time, bare or dressed; the ammo

-- The order of the categories (GetModelCatalog) in the menu, then their names; one that is not here comes at the end.
local ORDER = {
    'pistols', 'revolvers', 'special_pistols', 'submachine_guns', 'assault_rifles', 'tactical_rifles',
    'shotgun', 'sniper_rifles', 'heavy_weapons', 'throwables', 'melee_weapons', 'tools',
    'sports_equipment', 'spearguns',
}
local KINDS = {
    pistols = T('Pistols'), revolvers = T('Revolvers'), special_pistols = T('Special pistols'), submachine_guns = T('Submachine guns'), assault_rifles = T('Assault rifles'),
    tactical_rifles = T('Tactical rifles'), shotgun = T('Shotguns'), sniper_rifles = T('Sniper rifles'), heavy_weapons = T('Heavy weapons'), throwables = T('Throwables'),
    melee_weapons = T('Melee weapons'), tools = T('Tools'), sports_equipment = T('Sports equipment'), spearguns = T('Spearguns'),
}
local function kind(id) return KINDS[id] or id end
local TITLES = { all = T('All weapons'), favorites = T('Favorites'), recents = T('Recent') }

-- The technical name without the prefix they all share.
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

-- One weapon at a time, in hand; `pieces`: what it wears. With all of them at once, the character no longer knows which one to hold.
local function give(weapon, pieces)
    local ped = PlayerPedId()
    -- Bare, it also replaces the one that may have been dressed.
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
        title = T('Weapons'),
        items = {
            {
                label = T('Choose a weapon'),
                description = T('By category, with its name. Tab to search, F for your favorites.'),
                submenu = 'weapon_categories',
            },
            {
                label = T('Dressed weapons'),
                description = T('As the characters, the gangs and the police of the game carry them: sight, stock, finish…'),
                submenu = 'dressed_weapons',
            },
            {
                type = 'checkbox',
                label = T('Endless ammo'),
                description = T('You never run out of ammo.'),
                value = State.infinite_ammo,
                change = function(enabled)
                    State.infinite_ammo = enabled == true
                    SetPedInfiniteAmmoAllWeapons(PlayerPedId(), State.infinite_ammo)
                    Keep('infinite_ammo', State.infinite_ammo and function(ped) SetPedInfiniteAmmoAllWeapons(ped, true) end or nil)
                    return State.infinite_ammo and T('Endless ammo.') or T('Your ammo counts again.')
                end,
            },
            {
                type = 'checkbox',
                label = T('No reload'),
                description = T('The magazine does not run dry.'),
                value = State.no_reload,
                change = function(enabled)
                    State.no_reload = enabled == true
                    SetPedInfiniteAmmoClip(PlayerPedId(), State.no_reload)
                    Keep('no_reload', State.no_reload and function(ped) SetPedInfiniteAmmoClip(ped, true) end or nil)
                    return State.no_reload and T('No need to reload anymore.') or T('You have to reload again.')
                end,
            },
            {
                label = T('Give your weapons back'),
                description = T('All of them, in hand or put away. The ammo stays.'),
                action = function()
                    RemoveAllPedWeapons(PlayerPedId())
                    return T('You have no weapon anymore.')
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
            label = T('Favorites'),
            trailing = tostring(#Favorites.list('weapon:')),
            description = T('The weapons marked with a star (F on a weapon).'),
            submenu = 'weapon_list:favorites',
        },
        {
            label = T('Recent'),
            trailing = tostring(#Recents.list('weapon')),
            description = T('The last ones you took.'),
            submenu = 'weapon_list:recents',
        },
        {
            label = T('All'),
            trailing = tostring(#Catalog('weapons')),
            description = T('The whole list: Tab to search by name.'),
            submenu = 'weapon_list:all',
        },
        { type = 'separator', label = T('By category') },
    }
    local seen = {}
    for _, c in ipairs(ORDER) do
        if counts[c] then
            items[#items + 1] = { label = kind(c), trailing = tostring(counts[c]), submenu = 'weapon_list:' .. c }
            seen[c] = true
        end
    end
    for c, n in pairs(counts) do
        if not seen[c] then items[#items + 1] = { label = c, trailing = tostring(n), submenu = 'weapon_list:' .. c } end
    end
    return { title = T('Choose a weapon'), subtitle = T('Weapons'), items = items }
end

Levels.weapon_list = function(what)
    local items = {}
    for _, m in ipairs(weapons(what)) do
        items[#items + 1] = {
            label = weapon_name(m),
            trailing = technical_name(m),
            keywords = kind(m.category),
            favorite = 'weapon:' .. m.hash,
            description = ('%s · %s'):format(kind(m.category), m.model),
            action = function()
                give(m.hash)
                return T('"%s" is coming.'):format(weapon_name(m))
            end,
        }
    end
    if #items == 0 then
        local empty_label = what == 'favorites' and T('No favorite: F on a weapon adds it') or T('Nothing yet')
        items[1] = { label = empty_label, disabled = true }
    end
    return { title = TITLES[what] or kind(what), subtitle = T('Weapons'), items = items }
end

-- ── The dressed weapons ──────────────────────────────────────────────────────

-- Where a set of parts comes from, after its name; what is not here shows as it is.
local ORIGINS = {
    { '_character_', T('Character') }, { '_ambient_', T('Street') }, { '_mission_', T('Mission') }, { '_shop_', T('Shop') }, { '_brand_', T('Brand') },
}
local WHO = {
    law = T('Police'), dirtycop = T('Dirty cop'), military = T('Army'), cashcity = 'Cash City', generic = T('Passer-by'), prisontower = T('Prison tower'), pawn = T('Pawnbroker'),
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
    return preset:find('standard', 1, true) and T('Standard') or (preset:gsub('_', ' ')), T('Game')
end

Levels.dressed_weapons = function()
    local items = {}
    for _, m in ipairs(weapons('all')) do
        local presets = Presets[m.model]
        if presets then
            items[#items + 1] = { label = weapon_name(m), trailing = tostring(#presets), description = kind(m.category), keywords = m.model, submenu = 'dressed_weapon:' .. m.model }
        end
    end
    return { title = T('Dressed weapons'), subtitle = T('Weapons'), items = items }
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
                return T('"%s" is coming.'):format(title)
            end,
        }
    end
    return { title = title, subtitle = T('Dressed weapons'), items = items }
end
