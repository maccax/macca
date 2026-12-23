-- Authors : Macca
-- Date    : 2026-12-05
-- Desc    : counting the frames: Wait(0) hands over until the next one

local running = false

-- A loop that runs every frame only lasts as long as the measure: a thread in Wait(0) costs at every frame.
RegisterCommand('frames', function()
    if running then
        print('a measure is already running')
        return
    end
    running = true
    print(('counting the frames for %d s...'):format(Config.MeasureDuration // 1000))
    CreateThread(function()
        local start, frames = GetGameTimer(), 0
        while GetGameTimer() - start < Config.MeasureDuration do
            Wait(0)
            frames = frames + 1
        end
        local seconds = (GetGameTimer() - start) / 1000
        print(('%d frames in %.1f s: %.1f frames per second'):format(frames, seconds, frames / seconds))
        running = false
    end)
end, false)
