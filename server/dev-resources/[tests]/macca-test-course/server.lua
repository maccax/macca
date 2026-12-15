-- Banc de développement, deux conducteurs par instance. Adapter la ligne au circuit d'essai.
local ligne = { x = 111, y = 100, z = 30, nx = 1, ny = 0,
    demiLargeur = 8, demiHauteur = 3, vitesseMax = 125, intervalleUs = 250000 }
local courses, serial = {}, 0

local function broadcast(c, event, ...)
    for _, pilote in ipairs(c.pilotes) do
        if GetPlayerRoutingBucket(pilote.id) == c.instance then
            TriggerClientEvent(event, pilote.id, ...)
        elseif c.departUs then
            -- Supprimer aussi le compte à rebours du pilote sorti de l'instance.
            TriggerClientEvent('course:etat', pilote.id, 'course-annulee', c.id)
        end
    end
end

local function dire(c, texte)
    broadcast(c, 'course:etat', texte, c.id)
end

local function annuler(id)
    for instance, c in pairs(courses) do
        for _, pilote in ipairs(c.pilotes) do
            if pilote.id == id then
                courses[instance] = nil
                dire(c, 'course-annulee')
                break
            end
        end
    end
end

AddEventHandler('playerDropped', function() annuler(tonumber(source)) end)

RegisterNetEvent('course:inscription', function()
    local id = tonumber(source)
    local instance = GetPlayerRoutingBucket(id)
    local c = courses[instance]
    if c then
        if #c.pilotes == 2 or c.pilotes[1].id == id then return end
    else
        serial = serial + 1
        c = { id = serial, instance = instance, pilotes = {}, fin = GetGameTimer() + 60000 }
        courses[instance] = c
    end
    c.pilotes[#c.pilotes + 1] = { id = id }
    TriggerClientEvent('course:etat', id, 'course-pret-' .. #c.pilotes)
    if #c.pilotes == 2 then
        c.fin = GetGameTimer() + 5000
    end
end)

local function sample(id)
    local voiture, pos, us, mandat, seq = GetPlayerDriverSample(id)
    if voiture then return { voiture = voiture, pos = pos, us = us, mandat = mandat, seq = seq } end
end

local function grid(c, now)
    local a, b = sample(c.pilotes[1].id), sample(c.pilotes[2].id)
    if not a or not b or a.voiture == b.voiture then return end
    for _, s in ipairs({a, b}) do
        local age = now * 1000 - s.us
        if age > 750000 or age < -999 then return end
        if (s.pos.x - ligne.x) * ligne.nx + (s.pos.y - ligne.y) * ligne.ny >= 0 then
            return 'course-annulee-grille'
        end
    end
    c.pilotes[1].grille, c.pilotes[1].avant = a, a
    c.pilotes[2].grille, c.pilotes[2].avant = b, b
    c.at = now + 2500
    c.departUs = c.at * 1000
    c.margeUs = math.max(0, GetConvarInt('course_reviewMs', 20)) * 1000
    c.fin = GetGameTimer() + 62500
    broadcast(c, 'course:preparer', c.id, c.at)
end

RegisterNetEvent('course:signal', function(id, at, signal)
    local player = tonumber(source)
    local c = courses[GetPlayerRoutingBucket(player)]
    if not c or not c.at or c.id ~= id or c.at ~= at or c.refus then return end
    local now = GetNetworkTime()
    for _, p in ipairs(c.pilotes) do
        if p.id == player then
            if signal == 'refus' and not p.confirmed then
                c.refus = true
            elseif signal == 'pret' and not c.armed and now < at - 600 then
                p.ready = true
            elseif signal == 'parti' and c.validated and now >= at - 100 and now < at + 1500 then
                p.confirmed = true
            end
            return
        end
    end
end)

local function avancer(c)
    for _, pilote in ipairs(c.pilotes) do
        if GetPlayerRoutingBucket(pilote.id) ~= c.instance then return 'course-annulee' end
    end
    if c.refus then return 'course-annulee-signal' end
    if GetGameTimer() >= c.fin then return 'course-incomplete' end
    if #c.pilotes < 2 then return end
    local now = GetNetworkTime()
    if not c.departUs then return grid(c, now) end
    local a, b = c.pilotes[1], c.pilotes[2]
    for i, pilote in ipairs(c.pilotes) do
        if not pilote.arrivee then
            local message = ReleveCourse(pilote, sample(pilote.id), c.departUs, now * 1000 + 999, ligne)
            if message then return message end
            -- Ne pas conserver le feu vert d'un conducteur disparu après l'accord.
            -- À une demi-seconde du départ, exiger une pose dans la seconde écoulée.
            if now >= c.at - 500 and pilote.avant.us < c.departUs - 1500000 then
                return 'course-annulee-grille'
            end
            if pilote.arrivee and not c.premierRecu then
                c.premierRecu = i
                c.fin = GetGameTimer() + 1500
            end
        end
    end
    if not c.armed then
        if now >= c.at - 600 then return 'course-annulee-signal' end
        if a.ready and b.ready then
            c.armed = true
            -- Revoir la grille près du départ. Garder de quoi retransmettre
            -- sur les liaisons lentes, sans repousser la date déjà annoncée.
            local trip = math.max(GetPlayerPing(a.id), GetPlayerPing(b.id))
            c.checkAt = c.at - math.min(1200, math.max(350, 120 + 2 * trip))
            print('course-rtt-ms-' .. trip .. '-marge-ms-' .. (c.at - c.checkAt))
            broadcast(c, 'course:armer', c.id, c.at)
        end
    end
    if c.armed and not c.validated and now >= c.checkAt then
        if now >= c.at then return 'course-annulee-signal' end
        c.validated = true
        broadcast(c, 'course:validate', c.id, c.at)
    end
    if not a.confirmed or not b.confirmed then
        if now >= c.at + 1500 then return 'course-annulee-signal' end
    elseif a.arrivee and b.arrivee then
        return VerdictCourse(a.arrivee, b.arrivee, c.margeUs) .. '-recu-' .. c.premierRecu
    end
end

CreateThread(function()
    while true do
        Wait(0)
        for instance, c in pairs(courses) do
            local bilan = avancer(c)
            if bilan then
                courses[instance] = nil
                dire(c, bilan)
            end
        end
    end
end)
