-- Authors : Macca
-- Date    : 2026-12-23
-- Desc    : les ressources du serveur : les voir, les démarrer, les arrêter, les redémarrer

local resources, rights, asked_at = {}, {}, -10000
local STATES = { started = 'en marche', starting = 'démarre', stopping = 's’arrête', stopped = 'arrêtée' }
local ME = GetCurrentResourceName()

RegisterNetEvent('macca-admin-menu:resources', function(list, given)
    resources, rights = list, given
    Refresh()
end)

local function ask()
    asked_at = GetGameTimer()
    TriggerServerEvent('macca-admin-menu:resources:request')
end

-- Le serveur répond dans la console F8 ; la liste relue dit ce qui a changé.
local function command(line, message)
    return function()
        ExecuteCommand(line)
        SetTimeout(700, ask)
        return message
    end
end

Levels.resources = function()
    if GetGameTimer() - asked_at > 2000 then ask() end
    local running, items = 0, {}
    if rights.refresh then
        items[1] = {
            label = 'Relire le dossier',
            description = 'Les ressources ajoutées et les manifestes changés, sans rien redémarrer.',
            action = command('refresh', 'Le dossier est relu.'),
        }
        items[2] = { type = 'separator', label = 'Ressources' }
    end
    for _, r in ipairs(resources) do
        if r.state == 'started' then running = running + 1 end
        items[#items + 1] = { label = r.name, description = r.description, trailing = STATES[r.state] or r.state, submenu = 'resource:' .. r.name }
    end
    if #items == 0 then items[1] = { label = 'La liste arrive', disabled = true } end
    return { title = 'Ressources', subtitle = ('%d en marche sur %d'):format(running, #resources), items = items }
end

Levels.resource = function(name)
    local r
    for _, one in ipairs(resources) do
        if one.name == name then r = one end
    end
    if not r then return { title = name, items = { { label = 'Cette ressource n’est plus là', disabled = true } } } end
    local state, items = STATES[r.state] or r.state, {}
    if name == ME then
        items[1] = { label = 'C’est ce menu', description = ('Il se redémarre depuis la console : « restart %s ».'):format(ME), disabled = true }
    elseif r.state == 'started' then
        if rights.restart then
            items[1] = { label = 'Redémarrer', description = 'Chez tous les joueurs, ses fichiers relus.', action = command('restart ' .. name, name .. ' redémarre.') }
        end
        if rights.stop then
            items[#items + 1] = { label = 'Arrêter', description = 'Chez tous les joueurs. Celles qui dépendent d’elle s’arrêtent aussi.', action = command('stop ' .. name, name .. ' s’arrête.') }
        end
    elseif rights.start then
        items[1] = { label = 'Démarrer', description = 'Avec celles dont elle dépend.', action = command('start ' .. name, name .. ' démarre.') }
    end
    return { title = name, subtitle = r.version and ('%s · %s'):format(r.version, state) or state, items = items }
end
