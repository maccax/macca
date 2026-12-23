-- Authors : Macca
-- Date    : 2026-12-23
-- Desc    : les ressources du serveur, pour qui a le droit d'y toucher : leur nom, leur version, leur état

-- Démarrer, arrêter et redémarrer passent par les commandes du serveur : lui seul juge ces droits.
RegisterNetEvent('macca-admin-menu:resources:request', function()
    local player = source
    local rights, any = CommandRights(player, { 'start', 'stop', 'restart', 'refresh' })
    if not IsAllowed(player) or not any then return end
    local list = {}
    for i = 0, GetNumResources() - 1 do
        local name = GetResourceByFindIndex(i)
        list[#list + 1] = {
            name = name,
            state = GetResourceState(name),
            version = GetResourceMetadata(name, 'version', 0),
            description = GetResourceMetadata(name, 'description', 0),
        }
    end
    table.sort(list, function(a, b) return a.name < b.name end)
    TriggerClientEvent('macca-admin-menu:resources', player, list, rights)
end)
