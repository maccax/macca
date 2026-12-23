-- Authors : Macca
-- Date    : 2026-12-23
-- Desc    : les vêtements, les cheveux, les tatouages et la silhouette, pièce par pièce, sur le personnage

-- Les places du vestiaire (GetClothesSlots) qu'on montre, par famille, avec leur nom.
local GROUPS = {
    { id = 'clothes', label = 'Vêtements', slots = {
        tShirts = 'T-shirts', shirts = 'Chemises', tankTops = 'Débardeurs', baseTops = 'Hauts simples', hoodies = 'Sweats à capuche', sweatshirts = 'Sweats',
        jackets = 'Vestes', gilets = 'Gilets', vests = 'Gilets de sécurité', bodice = 'Bustiers', dress = 'Robes', skirts = 'Jupes', pants = 'Pantalons',
        shorts = 'Shorts', baseBottoms = 'Bas simples', fullbody = 'Combinaisons', swimsuit = 'Maillots de bain', aprons = 'Tabliers', cape = 'Capes', wraps = 'Paréos',
        shoes = 'Chaussures', boots = 'Bottes', socks = 'Chaussettes', gloves = 'Gants',
    } },
    { id = 'accessories', label = 'Accessoires', slots = {
        hats = 'Chapeaux', helmets = 'Casques', bandanas = 'Bandanas', masks = 'Masques', shades = 'Lunettes de soleil', specs = 'Lunettes de vue', goggles = 'Lunettes de protection',
        headphones = 'Casques audio', hairAccs = 'Accessoires de cheveux', neckwear = 'Autour du cou', bags = 'Sacs', backpacks = 'Sacs à dos', beltAttachments = 'À la ceinture',
        armorTorso = 'Gilets pare-balles', armorArm = 'Protections des bras', armorLeg = 'Protections des jambes', holstersLeg = 'Étuis de jambe', gunStraps = 'Bretelles d’arme',
        medical = 'Pansements', tags = 'Badges',
    } },
    { id = 'jewels', label = 'Bijoux', slots = {
        necklaces = 'Colliers', bracelets = 'Bracelets', braceletLeft = 'Bracelets, à gauche', rings = 'Bagues', watches = 'Montres', anklets = 'Chevillères', piercings = 'Piercings',
        bodyChains = 'Chaînes de corps', teethAccs = 'Dents',
    } },
    { id = 'hair', label = 'Cheveux, barbe et visage', slots = {
        hair = 'Coiffures', hairColor = 'Couleur des cheveux', wigs = 'Perruques', beard = 'Barbes', beardColor = 'Couleur de la barbe', mustache = 'Moustaches', chops = 'Favoris',
        chin = 'Boucs', stubble = 'Barbe de trois jours', brows = 'Sourcils', eyes = 'Yeux', skinTone = 'Teint', makeupLipstick = 'Rouge à lèvres', makeupEyeShadow = 'Fard à paupières',
        makeupEyeLiner = 'Eye-liner', makeupBlush = 'Blush', makeupLashes = 'Mascara', makeupFaceFull = 'Maquillage complet', fingernails = 'Ongles',
    } },
    { id = 'tattoos', label = 'Tatouages', prefix = 'tattoo' },
}
local group_of = {}
for _, g in ipairs(GROUPS) do group_of[g.id] = g end

-- Un tatouage se nomme par sa place : tattooArmSleeveLt, le bras gauche entier.
local PARTS = {
    { 'Arm', 'Bras' }, { 'Leg', 'Jambe' }, { 'Back', 'Dos' }, { 'Chest', 'Poitrine' }, { 'Stomach', 'Ventre' }, { 'Torso', 'Torse' }, { 'Ribs', 'Côtes' }, { 'Neck', 'Cou' },
    { 'Hand', 'Main' }, { 'Wrist', 'Poignet' }, { 'Ankle', 'Cheville' }, { 'Feet', 'Pied' }, { 'Hip', 'Hanche' }, { 'Collar', 'Clavicule' }, { 'Head', 'Crâne' }, { 'Face', 'Visage' },
}
local DETAILS = {
    { 'Sleeve', 'entier' }, { 'Full', 'entier' }, { 'Shoulder', 'épaule' }, { 'Elbow', 'coude' }, { 'Knee', 'genou' }, { 'Upr', 'haut' }, { 'Lwr', 'bas' }, { 'Mid', 'milieu' },
    { 'Fingers', 'doigts' }, { 'Forehead', 'front' }, { 'Temple', 'tempe' }, { 'Brow', 'sourcil' }, { 'Ear', 'oreille' }, { 'Bck', 'derrière' }, { 'Out', 'extérieur' },
}
local function tattoo_name(slot)
    local rest, words = slot:sub(#'tattoo' + 1), {}
    for _, part in ipairs(PARTS) do
        if rest:sub(1, #part[1]) == part[1] then words[1], rest = part[2], rest:sub(#part[1] + 1) break end
    end
    for _, detail in ipairs(DETAILS) do if rest:find(detail[1], 1, true) then words[#words + 1] = detail[2] end end
    if rest:find('Lt', 1, true) then words[#words + 1] = 'à gauche' elseif rest:find('Rt', 1, true) then words[#words + 1] = 'à droite' end
    return #words > 0 and table.concat(words, ', ') or slot
end

local function slot_name(slot)
    for _, g in ipairs(GROUPS) do if g.slots and g.slots[slot] then return g.slots[slot] end end
    return slot:sub(1, 6) == 'tattoo' and tattoo_name(slot) or slot
end

-- Ce que porte le personnage à cette place : { kit, state, slot }.
local function worn(ped, slot)
    for _, list in ipairs({ GetPedClothes(ped), GetPedBodyParts(ped) }) do
        for _, piece in ipairs(list) do if piece[3] == slot then return piece end end
    end
end

-- Le nom d'une pièce, tiré de son modèle : « beardbandholz_mr1_000_straight_l05_n » devient « Bandholz, straight l05 n ». Un tatouage n'a pas de nom : son rang.
local function piece_name(piece, rank)
    if piece.model == '' then return ('Motif %d'):format(rank) end
    local name, rest = piece.model:match('(%w+)_[mfu]%a%d_%d+_?(.*)$')
    if not name then return piece.model end
    local slot = piece.slot_key
    for _, start in ipairs({ slot, (slot:gsub('s$', '')) }) do
        if #name > #start and name:sub(1, #start):lower() == start:lower() then name = name:sub(#start + 1) break end
    end
    name = name:sub(1, 1):upper() .. name:sub(2)
    rest = rest:gsub('_ws%d+$', ''):gsub('_', ' ')
    return rest ~= '' and ('%s, %s'):format(name, rest) or name
end

-- Les pièces d'une place, pour un homme ou une femme ; lues une fois.
local catalogs = {}
local function pieces_of(slot, gender)
    local key = slot .. gender
    if not catalogs[key] then
        local list = {}
        for rank, piece in ipairs(GetClothesCatalog(slot)) do
            if piece.gender == gender or piece.gender == '' then
                piece.slot_key = slot
                piece.name = piece_name(piece, rank)
                list[#list + 1] = piece
            end
        end
        table.sort(list, function(a, b) return a.name < b.name end)
        catalogs[key] = list
    end
    return catalogs[key]
end

local function gender_of(ped) return IsPedMale(ped) and 'male' or 'female' end

-- Ce que chaque personnage portait avant qu'on y touche, pour le lui rendre.
local first = {}
local function remember(ped)
    if first[ped] then return end
    first[ped] = {}
    for _, list in ipairs({ GetPedClothes(ped), GetPedBodyParts(ped) }) do
        for _, piece in ipairs(list) do first[ped][piece[3]] = piece end
    end
end

local function put(ped, kit, state)
    remember(ped)
    SetPedClothes(ped, { { kit, state } })
end

-- Ce qui a changé revient ; ce qui a été ajouté s'en va.
local function undress(ped)
    local was, back = first[ped], {}
    if not was then return end
    for _, list in ipairs({ GetPedClothes(ped), GetPedBodyParts(ped) }) do
        for _, piece in ipairs(list) do if not was[piece[3]] then RemoveOutfitKitFromPed(ped, piece[1]) end end
    end
    for slot, piece in pairs(was) do
        local now = worn(ped, slot)
        if not now or now[1] % 4294967296 ~= piece[1] % 4294967296 then back[#back + 1] = { piece[1], piece[2] } end
    end
    if #back > 0 then SetPedClothes(ped, back) end
end

Levels.clothes = function()
    local items = {}
    for _, g in ipairs(GROUPS) do items[#items + 1] = { label = g.label, submenu = 'clothes_group:' .. g.id } end
    items[#items + 1] = { type = 'separator', label = '' }
    items[#items + 1] = {
        label = 'Tenue d’origine',
        description = 'Tout ce que vous avez ajouté s’en va.',
        disabled = first[PlayerPedId()] == nil,
        action = function()
            undress(PlayerPedId())
            Refresh(1500)
            return 'Vous revoilà comme au départ.'
        end,
    }
    return { title = 'Vêtements', subtitle = 'Personnage', items = items }
end

Levels.clothes_group = function(id)
    local group, ped = group_of[id], PlayerPedId()
    if not group then return Levels.clothes() end
    local gender, items = gender_of(ped), {}
    for _, slot in ipairs(GetClothesSlots()) do
        local label = group.slots and group.slots[slot] or (group.prefix and slot:sub(1, #group.prefix) == group.prefix and tattoo_name(slot))
        if label then
            local count = #pieces_of(slot, gender)
            if count > 0 then items[#items + 1] = { label = label, trailing = tostring(count), keywords = slot, submenu = 'clothes_slot:' .. slot } end
        end
    end
    table.sort(items, function(a, b) return a.label < b.label end)
    if #items == 0 then items[1] = { label = 'Rien pour ce personnage', disabled = true } end
    return { title = group.label, subtitle = 'Vêtements', items = items }
end

-- Une ligne par pièce : gauche et droite passent d'un coloris à l'autre, sur le personnage ; Entrée la met.
Levels.clothes_slot = function(slot)
    local ped = PlayerPedId()
    local now, items = worn(ped, slot), {}
    items[1] = {
        label = 'Retirer',
        disabled = not now,
        description = now and 'Enlever ce que vous portez là.' or 'Vous ne portez rien là.',
        action = function()
            local me = PlayerPedId()
            local piece = worn(me, slot)
            if piece then
                remember(me)
                RemoveOutfitKitFromPed(me, piece[1])
            end
            Refresh(600)
        end,
    }
    for _, piece in ipairs(pieces_of(slot, gender_of(ped))) do
        local options, current = {}, 0
        for i, kit in ipairs(piece.kits) do
            options[i] = { label = ('%d / %d'):format(i, #piece.kits) }
            if now and kit % 4294967296 == now[1] % 4294967296 then current = i end
        end
        local wear = function(choice)
            local kit = piece.kits[math.max(1, tonumber(choice) or 1)]
            if kit then put(PlayerPedId(), kit, piece.state) end
            Refresh(600)
        end
        items[#items + 1] = {
            type = 'list',
            label = piece.name,
            keywords = piece.model .. ' ' .. piece.color,
            description = piece.color ~= '' and ('%s · %s'):format(piece.model, piece.color) or piece.model,
            options = options,
            value = current,
            change = wear,
            action = wear,
        }
    end
    return { title = slot_name(slot), subtitle = 'Vêtements', items = items }
end

-- ── La silhouette ────────────────────────────────────────────────────────────

local SHAPES = {
    { slot = 'bodyShapeWeight', label = 'Corpulence', description = 'De la plus fine à la plus forte ; 11, celle du départ.' },
    { slot = 'bodyShapeMuscle', label = 'Muscles', description = 'De 1, au départ, à 11.' },
}

Levels.body = function()
    local ped, items = PlayerPedId(), {}
    for _, shape in ipairs(SHAPES) do
        local piece, now = GetClothesCatalog(shape.slot)[1], worn(ped, shape.slot)
        local current = shape.slot == 'bodyShapeWeight' and 11 or 1
        for i, kit in ipairs(piece.kits) do if now and kit % 4294967296 == now[1] % 4294967296 then current = i end end
        items[#items + 1] = {
            type = 'slider',
            label = shape.label,
            description = shape.description,
            min = 1,
            max = #piece.kits,
            step = 1,
            value = current,
            change = function(value)
                local kit = piece.kits[math.floor(tonumber(value) or 1)]
                if kit then put(PlayerPedId(), kit, piece.state) end
                Refresh(600)
            end,
        }
    end
    return { title = 'Silhouette', subtitle = 'Personnage', items = items }
end
