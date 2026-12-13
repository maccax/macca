-- Authors : Macca
-- Date    : 2026-12-06
-- Desc    : les lieux mémorisés du menu admin, gardés dans places.json (ils survivent au redémarrage)

-- Les lieux ne se lisent et ne s'écrivent qu'avec le droit du menu (IsAllowed, bootstrap\sv_main.lua).
local FILE = 'places.json'
local resource = GetCurrentResourceName()
local places = {}

local function load_places()
    local text = LoadResourceFile(resource, FILE)
    local data = text and json.decode(text)
    -- L'ancien fichier (lieux.json, champs nom et cap) : relu une fois, puis gardé sous le nouveau nom.
    if type(data) ~= 'table' then
        local old = LoadResourceFile(resource, 'lieux.json')
        data = old and json.decode(old)
        if type(data) == 'table' then
            for _, p in pairs(data) do
                if type(p) == 'table' then
                    p.name, p.heading, p.nom, p.cap = p.name or p.nom, p.heading or p.cap, nil, nil
                end
            end
            SaveResourceFile(resource, FILE, json.encode(data), -1)
        end
    end
    places = type(data) == 'table' and data or {}
end

-- Rangés par le numéro de case en texte : un objet JSON, jamais un tableau à trous.
local function list()
    local l = {}
    for i = 1, Config.places do
        l[i] = places[tostring(i)] or false
    end
    return l
end

load_places()

RegisterNetEvent('macca-admin-menu:places:request', function()
    if not IsAllowed(source) then
        return
    end
    TriggerClientEvent('macca-admin-menu:places', source, list())
end)

RegisterNetEvent('macca-admin-menu:places:save', function(slot, place)
    if not IsAllowed(source) then
        return
    end
    slot = tonumber(slot)
    if not slot or slot < 1 or slot > Config.places or slot ~= math.floor(slot) or type(place) ~= 'table' then
        return
    end
    local x, y, z = tonumber(place.x), tonumber(place.y), tonumber(place.z)
    if not (x and y and z) then
        return
    end
    places[tostring(slot)] = {
        name = tostring(place.name or ('Lieu ' .. slot)):sub(1, 32),
        x = x,
        y = y,
        z = z,
        heading = tonumber(place.heading) or 0.0,
    }
    SaveResourceFile(resource, FILE, json.encode(places), -1)
    TriggerClientEvent('macca-admin-menu:places', source, list())
end)
