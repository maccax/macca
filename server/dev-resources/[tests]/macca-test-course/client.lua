RegisterCommand('essaiCourse', function()
    TriggerServerEvent('course:inscription')
end)

local pending, last = nil, 0

RegisterNetEvent('course:etat', function(texte, id)
    if id and pending and id == pending.id then pending = nil end
    print(texte)
end)

local function refuse(race, reason)
    if race ~= pending then return end
    pending = nil
    TriggerServerEvent('course:signal', race.id, race.at, 'refus')
    print('course-refus-' .. reason .. '-' .. race.id)
end

local function check(race)
    local now, age, trip, errorMs, live, correction = GetNetworkTimeStatus()
    if not now or not live or age > 1500 or trip > 1000 or errorMs > 550 then
        return refuse(race, 'horloge')
    end
    race.peak = math.max(race.peak, correction)
    if now >= race.at then
        if correction > 20 then return refuse(race, 'correction') end
        if not race.validated or now - race.at > 100 then return refuse(race, 'retard') end
        pending = nil
        print('course-horloge-' .. race.id .. '-maximum-' .. race.peak .. '-reste-' .. correction)
        print('course-depart-' .. race.id .. '-' .. race.at .. '-' .. now)
        TriggerServerEvent('course:signal', race.id, race.at, 'parti')
    end
end

RegisterNetEvent('course:preparer', function(id, at)
    if id <= last then return end
    local race = { id = id, at = at, peak = 0 }
    pending, last = race, id
    print('course-programme-' .. id .. '-' .. at)
    check(race)
    if pending ~= race then return end
    TriggerServerEvent('course:signal', id, at, 'pret')
    CreateThread(function()
        while pending == race do
            check(race)
            Wait(0)
        end
    end)
end)

RegisterNetEvent('course:armer', function(id, at)
    local race = pending
    if not race or race.id ~= id or race.at ~= at or race.armed then return end
    -- L'accord initial laisse le temps de vérifier à nouveau la grille.
    check(race)
    if pending == race then
        race.armed = true
        print('course-armee-' .. id .. '-' .. at)
    end
end)

RegisterNetEvent('course:validate', function(id, at)
    local race = pending
    if not race or race.id ~= id or race.at ~= at or not race.armed or race.validated then return end
    -- À l'heure du départ, check refuse une validation encore absente.
    check(race)
    if pending == race then race.validated = true end
end)
