-- Authors : Macca
-- Date    : 2026-12-06
-- Desc    : la téléportation : avancer, monter, lieux mémorisés

-- Au volant, c'est le véhicule qui part, avec ceux qui sont dedans (15/12/2026) ; à pied ou passager, le joueur seul.
local function place_at(position, heading)
    local ped = PlayerPedId()
    local v = GetVehiclePedIsUsing(ped)
    local moved = (v ~= 0 and GetEntityType(v) == 2 and GetPedInVehicleSeat(v, -1) == ped) and v or ped
    SetEntityCoordsNoOffset(moved, position, false, false, false, 0.0)
    if heading then SetEntityHeading(moved, heading) end
end

Levels.teleport = function()
    local items = {
        {
            label = ('Avancer de %d m'):format(Config.forward),
            description = 'Droit devant vous.',
            action = function()
                local ped = PlayerPedId()
                local p = GetEntityCoords(ped)
                -- Le cap 0 regarde le nord (+y) et tourne vers l'ouest : devant soi, c'est (-sin, cos).
                local heading = math.rad(GetEntityHeading(ped))
                place_at(vector3(p.x - math.sin(heading) * Config.forward, p.y + math.cos(heading) * Config.forward, p.z))
                return ('Vous avancez de %d m.'):format(Config.forward)
            end,
        },
        {
            label = ('Monter de %d m'):format(Config.up),
            description = 'À la verticale.',
            action = function()
                local p = GetEntityCoords(PlayerPedId())
                place_at(vector3(p.x, p.y, p.z + Config.up))
                return ('Vous montez de %d m.'):format(Config.up)
            end,
        },
        { type = 'separator', label = 'Lieux mémorisés' },
    }
    for slot = 1, Config.places do
        items[#items + 1] = {
            label = ('Lieu %d'):format(slot),
            description = Places[slot] and 'Y aller, ou y mémoriser votre position.' or 'Case vide : mémorisez-y votre position.',
            trailing = Places[slot] and 'mémorisé' or 'vide',
            submenu = 'place:' .. slot,
        }
    end
    return { title = 'Téléportation', items = items }
end

-- Un lieu : y aller, ou y mémoriser sa position.
Levels.place = function(argument)
    local slot = tonumber(argument) or 1
    local place = Places[slot]
    return {
        title = ('Lieu %d'):format(slot),
        subtitle = place and 'mémorisé' or 'vide',
        items = {
            {
                label = 'Y aller',
                description = place and 'Vous y êtes placé, tourné comme au moment de le mémoriser.' or 'La case est vide.',
                disabled = not place,
                action = function()
                    place_at(vector3(place.x, place.y, place.z), place.heading)
                    return ('Vous êtes au %s.'):format(place.name)
                end,
            },
            {
                label = 'Mémoriser ma position ici',
                description = 'Votre position et votre cap actuels, gardés par le serveur.',
                action = function()
                    local ped = PlayerPedId()
                    local p = GetEntityCoords(ped)
                    local new_place = { name = ('Lieu %d'):format(slot), x = p.x, y = p.y, z = p.z, heading = GetEntityHeading(ped) }
                    Places[slot] = new_place
                    TriggerServerEvent('macca-admin-menu:places:save', slot, new_place)
                    return ('Lieu %d mémorisé.'):format(slot)
                end,
            },
        },
    }
end
