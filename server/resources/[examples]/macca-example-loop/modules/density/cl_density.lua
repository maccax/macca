-- Authors : Macca
-- Date    : 2026-12-05
-- Desc    : holding a native "this frame": the density of the population, said again at every frame

-- nil: we touch nothing, and no thread runs.
local factor = nil
-- Each thread keeps its round: a thread of a past round stops by itself.
local round = 0

local function hold()
    round = round + 1
    local my_round = round
    CreateThread(function()
        -- The game puts these factors back to 1 at every frame: they must be said again at every frame, hence Wait(0).
        while factor and my_round == round do
            SetVehicleDensityMultiplierThisFrame(factor)
            SetPedDensityMultiplierThisFrame(factor)
            Wait(0)
        end
    end)
end

RegisterCommand('density', function(_, args)
    if args[1] == 'off' then
        factor = nil
        print('density given back to the game')
        return
    end
    local wanted = tonumber(args[1]) or Config.Density
    if wanted < 0.0 or wanted > 1.0 then
        print('density <factor between 0 and 1>, or density off')
        return
    end
    if not factor then hold() end
    factor = wanted
    print(('density of vehicles and characters held at %.2f'):format(factor))
end, false)
