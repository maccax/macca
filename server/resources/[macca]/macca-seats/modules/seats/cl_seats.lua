-- Authors : Macca
-- Date    : 2026-12-17
-- Desc    : changer de place dans le véhicule où l'on est assis : seat1 … seat9, sur les touches 1 à 9 par défaut. Le pont
--           dit la nouvelle place au serveur et aux autres joueurs, quelle que soit sa cause ; le serveur a le dernier mot.

-- Quitter le volant d'un véhicule qui roule plus vite que ça (m/s) le laisserait sans conducteur.
local DRIVER_LEAVES_UNDER = 2.0

-- Le dernier changement (GetGameTimer), pour n'en faire qu'un toutes les Config.EveryMs.
local lastMs = nil

local function text(key)
    local texts = Locales[Config.Locale] or Locales.en or {}
    return texts[key] or key
end

local function say(key, ...)
    print(text(key):format(...))
end

-- La place du personnage dans le véhicule (−1 : le volant), ou nil.
local function seatOf(ped, vehicle, last)
    for seat = -1, last do
        if GetPedInVehicleSeat(vehicle, seat) == ped then return seat end
    end
    return nil
end

-- La place `number` (1 : le volant, 2 : à côté, 3 et plus : derrière), si elle existe et qu'elle est libre.
local function moveTo(number)
    local now = GetGameTimer()
    if lastMs and now - lastMs < Config.EveryMs then return end
    lastMs = now
    local ped = PlayerPedId()
    local vehicle = GetVehiclePedIsUsing(ped)
    -- À pied, les touches des chiffres servent à autre chose : rien à dire.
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
