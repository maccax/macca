-- Authors : Macca
-- Date    : 2026-12-23
-- Desc    : les personnes : des gardes du corps, des alliés, des ennemis, à votre place et avec l'arme de votre choix

-- Ceux que ce menu a fait venir.
local people = {}
-- Qui viendra, et avec quoi.
State.person = nil
State.person_weapon = 2

local WEAPONS = {
    { label = 'Sans arme' },
    { label = 'Pistolet', weapon = 'weaponspec_pistol_polymer_default' },
    { label = 'Mitraillette', weapon = 'weaponspec_smg_compact_default' },
    { label = 'Fusil à pompe', weapon = 'weaponspec_shotgun_pumpaction_default' },
    { label = 'Fusil d’assaut', weapon = 'weaponspec_autorifle_carbine_default' },
    { label = 'Batte', weapon = 'weaponspec_melee_bat_default' },
}
local ALLIES, ENEMIES = 'rel_player_ally', 'rel_macca_enemy'

local function forget_the_gone()
    for i = #people, 1, -1 do if not DoesEntityExist(people[i]) then table.remove(people, i) end end
end

-- Où, par rapport au joueur : à côté de lui, ou à quinze mètres devant pour un ennemi ; et qui vient, sans choix.
local ROLES = {
    guard = { offset = vector3(1.5, -1.0, 0.0), model = 's_m_x_di_privatesecurity_00', done = 'Il vous suit et vous défend.' },
    ally = { offset = vector3(0.0, 3.0, 0.0), model = 'a_m_x_aa_activewear_casual_mixed_mid_00', done = 'Il est de votre côté.' },
    enemy = { offset = vector3(0.0, 15.0, 0.0), model = 'a_m_x_aa_criminalcity_casual_mixed_mid_00', done = 'Il vous attaque.' },
}

-- Vos alliés et vos ennemis se détestent : ils se battent entre eux sans qu'on le leur demande.
local function take_sides(me)
    SetRelationshipBetweenGroups(5, ENEMIES, GetPedRelationshipGroupHash(me))
    SetRelationshipBetweenGroups(5, ENEMIES, ALLIES)
    SetRelationshipBetweenGroups(5, ALLIES, ENEMIES)
end

-- Un garde arrive avec ses armes, mais elles ne s'accrochent à lui qu'au bout d'une seconde environ, et le jeu ne les lâche pas avant.
local function disarm(ped)
    local bare, start, armed = GetHashKey('weaponspec_unarmed_default'), GetGameTimer(), false
    repeat
        Wait(50)
        local best = GetBestPedWeapon(ped, false)
        local has = best ~= 0 and best ~= bare
        if has then RemoveAllPedWeapons(ped) end
        -- Rien au bout d'une demi-seconde : il est venu les mains vides.
        if not has and (armed or GetGameTimer() - start > 500) then return end
        armed = armed or has
    until GetGameTimer() - start > 3000
end

local function bring(role)
    local me = PlayerPedId()
    local model = State.person and State.person.model.hash or GetHashKey(ROLES[role].model)
    local at = GetOffsetFromEntityInWorldCoords(me, ROLES[role].offset)
    local ped = CreatePed(0, model, at.x, at.y, at.z, GetEntityHeading(me) + (role == 'enemy' and 180.0 or 0.0), true, false)
    if ped == 0 then return Announce('Personne n’a pu venir (voir la console F8).', true) end
    people[#people + 1] = ped
    local choice = WEAPONS[State.person_weapon]
    -- Il n'aura que l'arme que vous avez choisie.
    disarm(ped)
    if choice.weapon then GiveWeaponToPed(ped, choice.weapon, 500, false, true) end
    take_sides(me)
    if role == 'enemy' then
        SetPedRelationshipGroupHash(ped, ENEMIES)
        TaskCombatPed(ped, me)
    else
        SetPedRelationshipGroupHash(ped, ALLIES)
        if role == 'guard' then
            -- Dans votre groupe, il vous suit et monte avec vous ; trop loin, le jeu le ramène.
            local group = GetPedGroupIndex(me)
            SetPedAsGroupLeader(me, group, false)
            SetPedAsGroupMember(ped, group)
            SetPedCanTeleportToGroupLeader(ped, group, true)
        end
    end
    Announce(ROLES[role].done)
end

local function row(role, label, description)
    return {
        label = label,
        description = description,
        action = function()
            CreateThread(function() bring(role) end)
            return 'Il arrive…'
        end,
    }
end

Levels.people = function()
    forget_the_gone()
    return {
        title = 'Personnes',
        items = {
            row('guard', 'Garde du corps', 'Il vous suit, monte avec vous et vous défend.'),
            row('ally', 'Allié', 'Il reste là, de votre côté.'),
            row('enemy', 'Ennemi', 'Il arrive à quinze mètres devant vous, et attaque.'),
            { type = 'separator', label = 'Qui, et avec quoi' },
            {
                label = 'Le personnage',
                trailing = State.person and State.person.name or 'Selon le rôle',
                description = 'Choisir qui vient, parmi tous les personnages du jeu.',
                submenu = 'person_groups',
            },
            {
                type = 'list',
                label = 'Son arme',
                options = WEAPONS,
                value = State.person_weapon,
                change = function(choice) State.person_weapon = math.max(1, math.min(#WEAPONS, math.floor(tonumber(choice) or 1))) end,
            },
            {
                label = 'Les renvoyer',
                trailing = tostring(#people),
                disabled = #people == 0,
                description = 'Ceux que vous avez fait venir s’en vont.',
                action = function()
                    for _, ped in ipairs(people) do DeleteEntity(ped) end
                    people = {}
                    return 'Ils sont partis.'
                end,
            },
        },
    }
end

-- Les mêmes listes que pour changer de personnage (cl_ped.lua) : ici, choisir ne fait que retenir.
Levels.person_groups = function()
    local level = Levels.ped_groups()
    level.title, level.subtitle = 'Le personnage', 'Personnes'
    for _, item in ipairs(level.items) do if item.submenu then item.submenu = item.submenu:gsub('^ped_list', 'person_list') end end
    return level
end

Levels.person_list = function(what)
    local level = Levels.ped_list(what, function(p)
        State.person = p
        return ('« %s » viendra.'):format(p.name)
    end)
    level.subtitle = 'Personnes'
    return level
end

-- La ressource arrêtée, ils s'en vont avec elle.
AddEventHandler('onClientResourceStop', function(resource)
    if resource ~= GetCurrentResourceName() then return end
    for _, ped in ipairs(people) do DeleteEntity(ped) end
end)
