-- Authors : Macca
-- Date    : 2026-12-17
-- Desc    : changes seat in the vehicle the player sits in: seat1 ... seat9, on the keys 1 to 9 by default. The bridge tells the
--           new seat to the server and to the other players, whatever caused it; the server has the last word.

-- Leaving the wheel of a vehicle that goes faster than this (m/s) would leave it without a driver.
local DRIVER_LEAVES_UNDER = 2.0

-- The last change (GetGameTimer): only one in Config.EveryMs.
local lastMs = nil

local function text(key)
    local language = Config.Locale or GetPlayerLanguage and GetPlayerLanguage() or 'en'
    local texts = Locales[language:sub(1, 2)] or Locales.en or {}
    return texts[key] or key
end

local function say(key, ...)
    print(text(key):format(...))
end

-- The seat of the ped in the vehicle (-1: the wheel), or nil.
local function seatOf(ped, vehicle, last)
    for seat = -1, last do
        if GetPedInVehicleSeat(vehicle, seat) == ped then return seat end
    end
    return nil
end

-- Seat `number` (1: the wheel, 2: next to it, 3 and up: the back), when it exists and is free.
local function moveTo(number)
    local now = GetGameTimer()
    if lastMs and now - lastMs < Config.EveryMs then return end
    lastMs = now
    local ped = PlayerPedId()
    local vehicle = GetVehiclePedIsUsing(ped)
    -- On foot, the number keys are for something else: nothing to say.
    if vehicle == 0 or not IsPedSittingInAnyVehicle(ped) then return end
    local seat = number - 2
    local last = GetVehicleMaxNumberOfPassengers(vehicle) - 1
    if seat > last then return say('no_such_seat', number) end
    local current = seatOf(ped, vehicle, last)
    if current == seat then return say('already_there', number) end
    if GetPedInVehicleSeat(vehicle, seat) ~= 0 then return say('seat_taken', number) end
    if current == -1 and GetEntitySpeed(vehicle) > DRIVER_LEAVES_UNDER then return say('too_fast') end
    SetPedIntoVehicle(ped, vehicle, seat)
end

for number = 1, 9 do
    local command = 'seat' .. number
    RegisterCommand(command, function() moveTo(number) end, false)
    local key = Config.Keys[number]
    if key then
        local label = number == 1 and text('key_driver') or text('key_seat'):format(number)
        RegisterKeyMapping(command, label, 'keyboard', key)
    end
end
