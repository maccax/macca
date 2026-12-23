-- Authors : Macca
-- Date    : 2026-12-05
-- Desc    : calling the exports of another resource, and giving it a function to call back

local COUNTER = 'macca-example-counter'
local notified = false

RegisterCommand('count', function(_, args)
    -- No dependency in the manifest: we look whether the other resource is running.
    if GetResourceState(COUNTER) ~= 'started' then
        print(COUNTER .. ' is not running: start ' .. COUNTER)
        return
    end
    if not notified then
        notified = true
        exports[COUNTER]:whenReached(10, function(total)
            print(('the counter reached 10 (it is at %d)'):format(total))
        end)
    end
    local total = exports[COUNTER]:add(tonumber(args[1]))
    print(('counter: %d'):format(total))
end, false)

-- The counter starts again from zero: our function left with it.
AddEventHandler('onClientResourceStop', function(resource)
    if resource == COUNTER then notified = false end
end)
