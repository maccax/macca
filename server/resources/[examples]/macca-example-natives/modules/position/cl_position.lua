-- Authors : Macca
-- Date    : 2026-12-06
-- Desc    : reading the state of the player through the natives of the game

-- A native is called by its name. GetEntityCoords returns a vector3 (its fields: x, y, z).
-- Those open to scripts have their page in docs/reference/natives. A closed one is refused, with a message.
RegisterCommand('position', function()
    local ped = PlayerPedId()
    local coords = GetEntityCoords(ped)
    local heading = GetEntityHeading(ped)
    local health, max_health = GetEntityHealth(ped), GetEntityMaxHealth(ped)
    local hours, minutes = GetClockHours(), GetClockMinutes()
    print(('position %.1f, %.1f, %.1f; heading %.0f°; health %d of %d; time of the game %02d:%02d')
        :format(coords.x, coords.y, coords.z, heading, health, max_health, hours, minutes))
end, false)
