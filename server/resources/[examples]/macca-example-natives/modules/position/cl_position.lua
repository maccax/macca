-- Authors : Macca
-- Date    : 2026-12-06
-- Desc    : lire l'état du joueur par les natives du jeu

-- Une native s'appelle par son nom. GetEntityCoords rend un vector3 (champs x, y, z).
-- Les natives ouvertes aux scripts sont dans natives\table.tsv ; une native fermée est refusée avec un message.
RegisterCommand('position', function()
    local ped = PlayerPedId()
    local coords = GetEntityCoords(ped)
    local heading = GetEntityHeading(ped)
    local health, max_health = GetEntityHealth(ped), GetEntityMaxHealth(ped)
    local hours, minutes = GetClockHours(), GetClockMinutes()
    print(('position %.1f, %.1f, %.1f ; cap %.0f° ; santé %d sur %d ; heure du jeu %02d:%02d')
        :format(coords.x, coords.y, coords.z, heading, health, max_health, hours, minutes))
end, false)
