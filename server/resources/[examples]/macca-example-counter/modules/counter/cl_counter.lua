-- Authors : Macca
-- Date    : 2026-12-05
-- Desc    : a counter that other resources read and move forward through exports

local total = 0
-- The functions to call when a threshold is reached: { threshold = n, callback = f }.
local waiting = {}

-- exports['macca-example-counter']:add(n) adds n (Config.Step without an argument) and returns the total.
exports('add', function(n)
    total = total + (tonumber(n) or Config.Step)
    for i = #waiting, 1, -1 do
        if total >= waiting[i].threshold then
            -- The function belongs to another resource: the call goes back there, and the total arrives as a copy.
            waiting[i].callback(total)
            table.remove(waiting, i)
        end
    end
    return total
end)

-- exports['macca-example-counter']:read() returns the total, and the resource that asks for it.
exports('read', function()
    return total, GetInvokingResource()
end)

-- exports['macca-example-counter']:whenReached(threshold, callback) calls callback(total) as soon as the total reaches the threshold.
exports('whenReached', function(threshold, callback)
    waiting[#waiting + 1] = { threshold = threshold, callback = callback }
end)
