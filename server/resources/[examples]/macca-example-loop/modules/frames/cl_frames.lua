-- Authors : Macca
-- Date    : 2026-12-05
-- Desc    : compter les images : Wait(0) rend la main jusqu'à l'image suivante

local running = false

-- Une boucle par image ne tourne que le temps de la mesure : un fil en Wait(0) coûte à chaque image.
RegisterCommand('frames', function()
    if running then
        print('une mesure est déjà en cours')
        return
    end
    running = true
    print(('je compte les images pendant %d s…'):format(Config.MeasureDuration // 1000))
    CreateThread(function()
        local start, frames = GetGameTimer(), 0
        while GetGameTimer() - start < Config.MeasureDuration do
            Wait(0)
            frames = frames + 1
        end
        local seconds = (GetGameTimer() - start) / 1000
        print(('%d images en %.1f s : %.1f images par seconde'):format(frames, seconds, frames / seconds))
        running = false
    end)
end, false)
