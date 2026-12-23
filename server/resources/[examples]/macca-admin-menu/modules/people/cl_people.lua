-- Authors : Macca
-- Date    : 2026-12-23
-- Desc    : les personnes : des gardes du corps, des alliés, des ennemis, à votre place et avec l'arme de votre choix

-- Ceux que ce menu a fait venir, et parmi eux vos gardes.
local people, guards = {}, {}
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
-- Deux groupes du jeu : vos alliés, et ceux qui vous en veulent. Un nom inventé ne ferait rien.
local ALLIES, ENEMIES = 'rel_player_ally', 'rel_player_enemy'

local function forget_the_gone()
    for i = #people, 1, -1 do if not DoesEntityExist(people[i]) then table.remove(people, i) end end
end

-- Où, par rapport au joueur : à côté de lui, ou à quinze mètres devant pour un ennemi ; et qui vient, sans choix.
local ROLES = {
    guard = { offset = vector3(1.5, -1.0, 0.0), model = 's_m_x_di_privatesecurity_00', done = 'Il vous suit et vous défend.' },
    ally = { offset = vector3(0.0, 3.0, 0.0), model = 'a_m_x_aa_activewear_casual_mixed_mid_00', done = 'Il est de votre côté.' },
    enemy = { offset = vector3(0.0, 15.0, 0.0), model = 'a_m_x_aa_criminalcity_casual_mixed_mid_00', done = 'Il vous attaque.' },
}

-- Qui s'en prend à vous, ou à votre garde : le plus proche de lui.
local function attacker(guard, me)
    local found, near
    for _, ped in ipairs(GetGamePool('CPed')) do
        if ped ~= me and ped ~= guard and GetEntityHealth(ped) > 0 and (IsPedInCombat(ped, me) or IsPedInCombat(ped, guard)) then
            local distance = #(GetEntityCoords(ped) - GetEntityCoords(guard))
            if not near or distance < near then found, near = ped, distance end
        end
    end
    return found
end

-- De lui-même, un garde ne réagit qu'aux coups de feu, et pas toujours : l'ordre lui est donné. Le fil s'arrête avec le dernier garde.
local watching = false
local function watch_over()
    if watching then return end
    watching = true
    CreateThread(function()
        while #guards > 0 do
            local me = PlayerPedId()
            for i = #guards, 1, -1 do
                local guard = guards[i]
                if not DoesEntityExist(guard) or GetEntityHealth(guard) <= 0 then
                    table.remove(guards, i)
                elseif not IsPedInCombat(guard, 0) then
                    local foe = attacker(guard, me)
                    if foe then TaskCombatPed(guard, foe) end
                end
            end
            Wait(400)
        end
        watching = false
    end)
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
    RemoveAllPedWeapons(ped)
    if choice.weapon then GiveWeaponToPed(ped, choice.weapon, 500, false, true) end
    -- Ils vont au bout : aucune raison de fuir, et ils avancent en combattant.
    SetPedFleeAttributes(ped, 2047, false)
    SetPedCombatMovement(ped, 2)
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
            guards[#guards + 1] = ped
            watch_over()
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
