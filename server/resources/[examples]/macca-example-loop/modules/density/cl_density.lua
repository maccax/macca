-- Authors : Macca
-- Date    : 2026-12-05
-- Desc    : tenir une native « this frame » : la densité de la population, à redire à chaque image

-- nil : on ne touche à rien, aucun fil ne tourne.
local factor = nil
-- Chaque fil garde son tour : un fil d'un tour passé s'arrête de lui-même.
local round = 0

local function hold()
    round = round + 1
    local my_round = round
    CreateThread(function()
        -- Le jeu remet ces facteurs à 1 à chaque image : il faut les redire à chaque image, d'où Wait(0).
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
        print('densité rendue au jeu')
        return
    end
    local wanted = tonumber(args[1]) or Config.Density
    if wanted < 0.0 or wanted > 1.0 then
        print('density <facteur entre 0 et 1> ou density off')
        return
    end
    if not factor then hold() end
    factor = wanted
    print(('densité des véhicules et des personnages tenue à %.2f'):format(factor))
end, false)
