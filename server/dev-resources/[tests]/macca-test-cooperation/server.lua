-- Une étape de développement pour une équipe de deux dans l'instance 0.
-- Le point de chaque participant fait partie du même enregistrement que l'objectif.
local cle = 'etape-1'
local x, y, z, rayon = 20, 100, 30, 3
local a, b, attente

local function identite(id)
    return GetPlayerIdentifierByType(id, 'macca')
end

local function valide(s)
    return s and #s == 38 and s:match('^macca:%x+$')
end

local function charger()
    local etat = GetResourceKvpStatus()
    if etat == 'unreadable' or etat == 'memory' then return false end
    local donnees = GetResourceKvpString(cle)
    if not donnees then
        -- Une valeur d'un autre type ne doit pas passer pour une nouvelle mission.
        local recherche = StartFindKvp(cle)
        local premier = FindKvp(recherche)
        EndFindKvp(recherche)
        return premier ~= cle
    end
    a, b = donnees:match('^v1|([^|]+)|([^|]*)$')
    if b == '' then b = nil end
    return valide(a) and (not b or (valide(b) and b ~= a))
end

local lisible = charger()

local function dire(id, texte)
    TriggerClientEvent('coop:etat', id, texte)
end

local function bilan(id, joueur)
    if joueur ~= a and joueur ~= b then
        dire(id, b and 'equipe-complete' or 'sans-participation')
    else
        dire(id, b and 'etape-2-point-1' or 'etape-1-point-0')
    end
end

local function sauvegarder()
    if attente then return end
    SetResourceKvp(cle, 'v1|' .. a .. '|' .. (b or ''))
    attente = true
    CreateThread(function()
        -- Le fil des autres missions reste disponible pendant l'écriture.
        local limite = GetGameTimer() + 5000
        while GetResourceKvpStatus() ~= 'saved' and GetGameTimer() < limite do
            if GetResourceKvpStatus() == 'failed' then break end
            Wait(0)
        end
        local ok = GetResourceKvpStatus() == 'saved'
        attente = false
        -- Relire les identités et l'instance après l'attente. Un numéro peut avoir changé.
        for _, numero in ipairs(GetPlayers()) do
            local id = tonumber(numero)
            local joueur = identite(id)
            if joueur and (joueur == a or joueur == b) and GetPlayerRoutingBucket(id) == 0 then
                if ok then
                    bilan(id, joueur)
                    if b then TriggerClientEvent('coop:terminee', id) end
                else
                    dire(id, 'ecriture-en-attente')
                end
            end
        end
    end)
end

local function demande(id, valider)
    local joueur = identite(id)
    if not valide(joueur) then return dire(id, 'identite-requise') end
    if GetPlayerRoutingBucket(id) ~= 0 then return dire(id, 'autre-instance') end
    if not lisible then return dire(id, 'sauvegarde-indisponible') end
    if attente then return dire(id, 'ecriture-en-attente') end
    local etat = GetResourceKvpStatus()
    if etat ~= 'saved' then
        if etat == 'failed' and valider and (joueur == a or joueur == b) then
            return sauvegarder()
        end
        return dire(id, 'ecriture-en-attente')
    end
    if not valider or b or a == joueur then return bilan(id, joueur) end
    local pos, us, _, _, vivant = GetPlayerPoseSample(id)
    if not pos or not vivant then return dire(id, 'presence-requise') end
    local age = GetNetworkTime() * 1000 - us
    if age < -250000 or age > 1000000 then return dire(id, 'position-perimee') end
    local dx, dy, dz = pos.x - x, pos.y - y, pos.z - z
    if dx * dx + dy * dy + dz * dz > rayon * rayon then return dire(id, 'hors-zone') end
    if a then b = joueur else a = joueur end
    sauvegarder()
end

RegisterNetEvent('coop:valider', function() demande(tonumber(source), true) end)
RegisterNetEvent('coop:bilan', function() demande(tonumber(source), false) end)
