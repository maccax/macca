-- Authors : Macca
-- Date    : 2026-12-23
-- Desc    : the resources of the server: see, start, stop and restart them

local resources, rights, asked_at = {}, {}, -10000
local STATES = { started = T('running'), starting = T('starting'), stopping = T('stopping'), stopped = T('stopped') }
local ME = GetCurrentResourceName()

RegisterNetEvent('macca-admin-menu:resources', function(list, given)
    resources, rights = list, given
    Refresh()
end)

local function ask()
    asked_at = GetGameTimer()
    TriggerServerEvent('macca-admin-menu:resources:request')
end

-- The server answers in the F8 console; the list, read again, tells what changed.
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
            label = T('Read the folder again'),
            description = T('The resources added and the manifests changed, without restarting anything.'),
            action = command('refresh', T('The folder was read again.')),
        }
        items[2] = { type = 'separator', label = T('Resources') }
    end
    for _, r in ipairs(resources) do
        if r.state == 'started' then running = running + 1 end
        items[#items + 1] = { label = r.name, description = r.description, trailing = STATES[r.state] or r.state, submenu = 'resource:' .. r.name }
    end
    if #items == 0 then items[1] = { label = T('The list is coming'), disabled = true } end
    return { title = T('Resources'), subtitle = T('%d running out of %d'):format(running, #resources), items = items }
end

Levels.resource = function(name)
    local r
    for _, one in ipairs(resources) do
        if one.name == name then r = one end
    end
    if not r then return { title = name, items = { { label = T('This resource is no longer here'), disabled = true } } } end
    local state, items = STATES[r.state] or r.state, {}
    if name == ME then
        items[1] = { label = T('It is this menu'), description = T('It restarts from the console: "restart %s".'):format(ME), disabled = true }
    elseif r.state == 'started' then
        if rights.restart then
            items[1] = { label = T('Restart'), description = T('For every player, its files read again.'), action = command('restart ' .. name, name .. T(' restarts.')) }
        end
        if rights.stop then
            items[#items + 1] = { label = T('Stop'), description = T('For every player. Those that depend on it stop too.'), action = command('stop ' .. name, name .. T(' stops.')) }
        end
    elseif rights.start then
        items[1] = { label = T('Start'), description = T('With those it depends on.'), action = command('start ' .. name, name .. T(' starts.')) }
    end
    return { title = name, subtitle = r.version and ('%s · %s'):format(r.version, state) or state, items = items }
end
