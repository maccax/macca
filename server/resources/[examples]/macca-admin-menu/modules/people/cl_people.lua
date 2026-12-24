-- Authors : Macca
-- Date    : 2026-12-23
-- Desc    : the people: bodyguards, allies, enemies, where you are and with the weapon you choose

-- Those this menu brought in, and your guards among them.
local people, guards = {}, {}
-- Who will come, and with what.
State.person = nil
State.person_weapon = 2

local WEAPONS = {
    { label = T('Unarmed') },
    { label = T('Pistol'), weapon = 'weaponspec_pistol_polymer_default' },
    { label = T('Submachine gun'), weapon = 'weaponspec_smg_compact_default' },
    { label = T('Shotgun'), weapon = 'weaponspec_shotgun_pumpaction_default' },
    { label = T('Assault rifle'), weapon = 'weaponspec_autorifle_carbine_default' },
    { label = T('Bat'), weapon = 'weaponspec_melee_bat_default' },
}
-- Two groups of the game: your allies, and those who are after you. A made-up name would do nothing.
local ALLIES, ENEMIES = 'rel_player_ally', 'rel_player_enemy'

local function forget_the_gone()
    for i = #people, 1, -1 do if not DoesEntityExist(people[i]) then table.remove(people, i) end end
end

-- Where, seen from the player: next to them, or fifteen metres ahead for an enemy; and who comes when nobody was chosen.
local ROLES = {
    guard = { offset = vector3(1.5, -1.0, 0.0), model = 's_m_x_di_privatesecurity_00', done = T('They follow you and defend you.') },
    ally = { offset = vector3(0.0, 3.0, 0.0), model = 'a_m_x_aa_activewear_casual_mixed_mid_00', done = T('They are on your side.') },
    enemy = { offset = vector3(0.0, 15.0, 0.0), model = 'a_m_x_aa_criminalcity_casual_mixed_mid_00', done = T('They attack you.') },
}

-- Who attacks you, or your guard: the one closest to the guard.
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

-- On its own a guard only reacts to gunshots, and not always: it is told what to do. The thread ends with the last guard.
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
    if ped == 0 then return Announce(T('Nobody could come (see the F8 console).'), true) end
    people[#people + 1] = ped
    local choice = WEAPONS[State.person_weapon]
    -- It only has the weapon you chose.
    RemoveAllPedWeapons(ped)
    if choice.weapon then GiveWeaponToPed(ped, choice.weapon, 500, false, true) end
    -- They go all the way: no reason to flee, and they move forward as they fight.
    SetPedFleeAttributes(ped, 2047, false)
    SetPedCombatMovement(ped, 2)
    if role == 'enemy' then
        SetPedRelationshipGroupHash(ped, ENEMIES)
        TaskCombatPed(ped, me)
    else
        SetPedRelationshipGroupHash(ped, ALLIES)
        if role == 'guard' then
            -- In your group it follows you and gets in with you; too far away, the game brings it back.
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
            return T('They are coming…')
        end,
    }
end

Levels.people = function()
    forget_the_gone()
    return {
        title = T('People'),
        items = {
            row('guard', T('Bodyguard'), T('They follow you, ride with you and defend you.')),
            row('ally', T('Ally'), T('They stay there, on your side.')),
            row('enemy', T('Enemy'), T('They arrive fifteen meters ahead of you, and attack.')),
            { type = 'separator', label = T('Who, and with what') },
            {
                label = T('The character'),
                trailing = State.person and State.person.name or T('Depending on the role'),
                description = T('Choose who comes, among all the characters of the game.'),
                submenu = 'person_groups',
            },
            {
                type = 'list',
                label = T('Their weapon'),
                options = WEAPONS,
                value = State.person_weapon,
                change = function(choice) State.person_weapon = math.max(1, math.min(#WEAPONS, math.floor(tonumber(choice) or 1))) end,
            },
            {
                label = T('Send them away'),
                trailing = tostring(#people),
                disabled = #people == 0,
                description = T('Those you brought in go away.'),
                action = function()
                    for _, ped in ipairs(people) do DeleteEntity(ped) end
                    people = {}
                    return T('They are gone.')
                end,
            },
        },
    }
end

-- The same lists as when you change character (cl_ped.lua): here, choosing only remembers it.
Levels.person_groups = function()
    local level = Levels.ped_groups()
    level.title, level.subtitle = T('The character'), T('People')
    for _, item in ipairs(level.items) do if item.submenu then item.submenu = item.submenu:gsub('^ped_list', 'person_list') end end
    return level
end

Levels.person_list = function(what)
    local level = Levels.ped_list(what, function(p)
        State.person = p
        return T('"%s" will come.'):format(p.name)
    end)
    level.subtitle = T('People')
    return level
end

-- When the resource stops, they go with it.
AddEventHandler('onClientResourceStop', function(resource)
    if resource ~= GetCurrentResourceName() then return end
    for _, ped in ipairs(people) do DeleteEntity(ped) end
end)
