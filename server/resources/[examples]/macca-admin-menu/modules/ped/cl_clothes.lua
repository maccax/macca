-- Authors : Macca
-- Date    : 2026-12-23
-- Desc    : clothes, hair, tattoos and body shape, piece by piece, on the character

-- The slots shown (GetClothesSlots), by family, with their names.
local GROUPS = {
    { id = 'clothes', label = T('Clothes'), slots = {
        tShirts = T('T-shirts'), shirts = T('Shirts'), tankTops = T('Tank tops'), baseTops = T('Basic tops'), hoodies = T('Hoodies'), sweatshirts = T('Sweatshirts'),
        jackets = T('Jackets'), gilets = T('Gilets'), vests = T('Safety vests'), bodice = T('Bodices'), dress = T('Dresses'), skirts = T('Skirts'), pants = T('Pants'),
        shorts = T('Shorts'), baseBottoms = T('Basic bottoms'), fullbody = T('Full body suits'), swimsuit = T('Swimsuits'), aprons = T('Aprons'), cape = T('Capes'), wraps = T('Wraps'),
        shoes = T('Shoes'), boots = T('Boots'), socks = T('Socks'), gloves = T('Gloves'),
    } },
    { id = 'accessories', label = T('Accessories'), slots = {
        hats = T('Hats'), helmets = T('Helmets'), bandanas = T('Bandanas'), masks = T('Masks'), shades = T('Sunglasses'), specs = T('Glasses'), goggles = T('Goggles'),
        headphones = T('Headphones'), hairAccs = T('Hair accessories'), neckwear = T('Around the neck'), bags = T('Bags'), backpacks = T('Backpacks'), beltAttachments = T('On the belt'),
        armorTorso = T('Body armor'), armorArm = T('Arm guards'), armorLeg = T('Leg guards'), holstersLeg = T('Leg holsters'), gunStraps = T('Gun straps'),
        medical = T('Bandages'), tags = T('Badges'),
    } },
    { id = 'jewels', label = T('Jewelry'), slots = {
        necklaces = T('Necklaces'), bracelets = T('Bracelets'), braceletLeft = T('Bracelets, left'), rings = T('Rings'), watches = T('Watches'), anklets = T('Anklets'), piercings = T('Piercings'),
        bodyChains = T('Body chains'), teethAccs = T('Teeth'),
    } },
    { id = 'hair', label = T('Hair, beard and face'), slots = {
        hair = T('Haircuts'), hairColor = T('Hair color'), wigs = T('Wigs'), beard = T('Beards'), beardColor = T('Beard color'), mustache = T('Mustaches'), chops = T('Sideburns'),
        chin = T('Goatees'), stubble = T('Stubble'), brows = T('Eyebrows'), eyes = T('Eyes'), skinTone = T('Skin tone'), makeupLipstick = T('Lipstick'), makeupEyeShadow = T('Eye shadow'),
        makeupEyeLiner = T('Eyeliner'), makeupBlush = T('Blush'), makeupLashes = T('Mascara'), makeupFaceFull = T('Full makeup'), fingernails = T('Nails'),
    } },
    { id = 'tattoos', label = T('Tattoos'), prefix = 'tattoo' },
}
local group_of = {}
for _, g in ipairs(GROUPS) do group_of[g.id] = g end

-- A tattoo is named after its slot: tattooArmSleeveLt, the whole left arm.
local PARTS = {
    { 'Arm', T('Arm') }, { 'Leg', T('Leg') }, { 'Back', T('Back') }, { 'Chest', T('Chest') }, { 'Stomach', T('Stomach') }, { 'Torso', T('Torso') }, { 'Ribs', T('Ribs') }, { 'Neck', T('Neck') },
    { 'Hand', T('Hand') }, { 'Wrist', T('Wrist') }, { 'Ankle', T('Ankle') }, { 'Feet', T('Foot') }, { 'Hip', T('Hip') }, { 'Collar', T('Collarbone') }, { 'Head', T('Head') }, { 'Face', T('Face') },
}
local DETAILS = {
    { 'Sleeve', T('full') }, { 'Full', T('full') }, { 'Shoulder', T('shoulder') }, { 'Elbow', T('elbow') }, { 'Knee', T('knee') }, { 'Upr', T('upper') }, { 'Lwr', T('lower') }, { 'Mid', T('middle') },
    { 'Fingers', T('fingers') }, { 'Forehead', T('forehead') }, { 'Temple', T('temple') }, { 'Brow', T('brow') }, { 'Ear', T('ear') }, { 'Bck', T('back') }, { 'Out', T('outer') },
}
local function tattoo_name(slot)
    local rest, words = slot:sub(#'tattoo' + 1), {}
    for _, part in ipairs(PARTS) do
        if rest:sub(1, #part[1]) == part[1] then words[1], rest = part[2], rest:sub(#part[1] + 1) break end
    end
    for _, detail in ipairs(DETAILS) do if rest:find(detail[1], 1, true) then words[#words + 1] = detail[2] end end
    if rest:find('Lt', 1, true) then words[#words + 1] = T('left') elseif rest:find('Rt', 1, true) then words[#words + 1] = T('right') end
    return #words > 0 and table.concat(words, ', ') or slot
end

local function slot_name(slot)
    for _, g in ipairs(GROUPS) do if g.slots and g.slots[slot] then return g.slots[slot] end end
    return slot:sub(1, 6) == 'tattoo' and tattoo_name(slot) or slot
end

-- What the character wears in this slot: { kit, state, slot }.
local function worn(ped, slot)
    for _, list in ipairs({ GetPedClothes(ped), GetPedBodyParts(ped) }) do
        for _, piece in ipairs(list) do if piece[3] == slot then return piece end end
    end
end

-- The name of a piece, from its model: "beardbandholz_mr1_000_straight_l05_n" becomes "Bandholz, straight l05 n". A tattoo has no name: its rank.
local function piece_name(piece, rank)
    if piece.model == '' then return T('Pattern %d'):format(rank) end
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

-- The pieces of a slot, for a man or a woman; read once.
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

-- What each character wore before any change, to give it back.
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

-- What has changed comes back; what was added goes away.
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
        label = T('First outfit'),
        description = T('Everything you added goes away.'),
        disabled = first[PlayerPedId()] == nil,
        action = function()
            undress(PlayerPedId())
            Refresh(1500)
            return T('You are back as you were at first.')
        end,
    }
    return { title = T('Clothes'), subtitle = T('Character'), items = items }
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
    if #items == 0 then items[1] = { label = T('Nothing for this character'), disabled = true } end
    return { title = group.label, subtitle = T('Clothes'), items = items }
end

-- A line per piece: left and right go from one colour to the next, on the character; Enter puts it on.
Levels.clothes_slot = function(slot)
    local ped = PlayerPedId()
    local now, items = worn(ped, slot), {}
    items[1] = {
        label = T('Take off'),
        disabled = not now,
        description = now and T('Take off what you wear there.') or T('You wear nothing there.'),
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
    return { title = slot_name(slot), subtitle = T('Clothes'), items = items }
end

-- ── The body shape ───────────────────────────────────────────────────────────

local SHAPES = {
    { slot = 'bodyShapeWeight', label = T('Build'), description = T('From the thinnest to the heaviest; 11 is the first one.') },
    { slot = 'bodyShapeMuscle', label = T('Muscles'), description = T('From 1, the first one, to 11.') },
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
    return { title = T('Body shape'), subtitle = T('Character'), items = items }
end
