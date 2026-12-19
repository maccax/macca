-- Authors : Macca
-- Date    : 2026-12-06
-- Desc    : le menu admin en liste : la pile des niveaux, les gestes

-- Les niveaux du menu, par nom : function(argument) -> { title, subtitle, items }. Un item :
--   type        'button' (par défaut), 'checkbox', 'list', 'slider' ou 'separator'
--   label, description, trailing (texte à droite d'un bouton), locked (libellé d'un item verrouillé), disabled
--   value       checkbox : booléen ; list : rang à partir de 1 ; slider : la valeur
--   options     list : { { label = '…' }, … } ; min, max, step : slider
--   submenu     le niveau qu'ouvre le bouton : 'nom' ou 'nom:argument'
--   action      function(value) -> message, au choix (Entrée)
--   change      function(value) -> message, au changement (checkbox, list, slider)
--   favorite    la clé du favori de la ligne ('vehicle:<empreinte>') : F l'ajoute ou la retire (Favorites)
--   keywords    des mots en plus pour la recherche (Tab) : le nom technique d'un modèle
-- Le message s'affiche sous le menu ; une erreur est attrapée et dite.
Levels = {}
-- L'état que les modules tiennent (interrupteurs, météo choisie).
State = {}
-- Les lieux mémorisés, gardés par le serveur : une table par case, ou false.
Places = {}

-- Les sections du premier niveau, dans cet ordre ; une section sans niveau est
-- verrouillée « bientôt ».
local SECTIONS = {
    { id = 'player', label = 'Joueur', description = 'Votre santé, et ce qui peut vous atteindre.' },
    { id = 'ped', label = 'Personnage', description = 'Devenir quelqu’un d’autre, vos vêtements, votre corps.' },
    { id = 'weapons', label = 'Armes', description = 'Une arme au choix, par catégorie ; les munitions.' },
    { id = 'vehicles', label = 'Véhicules', description = 'Faire apparaître, votre voiture, vos véhicules.' },
    { id = 'people', label = 'Personnes', description = 'Faire apparaître des alliés, des ennemis, des gardes du corps.' },
    { id = 'world', label = 'Monde', description = 'L’heure, le temps qu’il fait, la population.' },
    { id = 'police', label = 'Police', description = 'Le niveau de recherche.' },
    { id = 'teleport', label = 'Téléportation', description = 'Se déplacer d’un coup, et retrouver ses lieux.' },
    { id = 'money', label = 'Argent et histoire', description = 'L’argent, la banque ; passer une étape ou une cinématique.' },
    { id = 'camera', label = 'Caméra et interface', description = 'Première personne, caméra libre, cacher l’interface.' },
    { id = 'developer', label = 'Développeur', description = 'La table des natives, les scripts du jeu, la population.' },
}

-- Le catalogue des modèles du jeu (GetModelCatalog), lu une fois par genre : 'vehicles', 'peds', 'weapons'.
local catalogs = {}
function Catalog(kind)
    catalogs[kind] = catalogs[kind] or GetModelCatalog(kind)
    return catalogs[kind]
end

-- Les favoris et les récents rangés sous les anciens noms (avant le 10/12/2026) : relus une fois, sous les nouveaux.
local OLD_KINDS = { vehicule = 'vehicle', arme = 'weapon', personnage = 'ped' }
local function migrate_old_kvp()
    local old, h = {}, StartFindKvp('favori:')
    local k = FindKvp(h)
    while k do
        old[#old + 1] = k
        k = FindKvp(h)
    end
    EndFindKvp(h)
    for _, key in ipairs(old) do
        local kind, rest = key:sub(#'favori:' + 1):match('^([^:]+):(.*)$')
        if kind and OLD_KINDS[kind] then SetResourceKvp('favorite:' .. OLD_KINDS[kind] .. ':' .. rest, '1') end
        DeleteResourceKvp(key)
    end
    for old_kind, kind in pairs(OLD_KINDS) do
        local v = GetResourceKvpString('recents:' .. old_kind)
        if v then
            if not GetResourceKvpString('recents:' .. kind) then SetResourceKvp('recents:' .. kind, v) end
            DeleteResourceKvp('recents:' .. old_kind)
        end
    end
end
migrate_old_kvp()

-- Les favoris (F) : une clé par ligne ('vehicle:<empreinte>'), gardée d'une partie à l'autre (SetResourceKvp),
-- lue une fois en mémoire (une liste de 2 714 personnages ne fait pas 2 714 lectures).
Favorites = {}
local favorites
local function favorites_map()
    if favorites then return favorites end
    favorites = {}
    local p = StartFindKvp('favorite:')
    local k = FindKvp(p)
    while k do
        favorites[k:sub(#'favorite:' + 1)] = true
        k = FindKvp(p)
    end
    EndFindKvp(p)
    return favorites
end
function Favorites.has(key) return key ~= nil and favorites_map()[key] == true end
function Favorites.set(key, enabled)
    favorites_map()[key] = enabled or nil
    if enabled then SetResourceKvp('favorite:' .. key, '1') else DeleteResourceKvp('favorite:' .. key) end
end
-- Les clés des favoris qui commencent par `prefix` ('vehicle:').
function Favorites.list(prefix)
    local keys = {}
    for key in pairs(favorites_map()) do
        if key:sub(1, #prefix) == prefix then keys[#keys + 1] = key end
    end
    return keys
end

-- Les derniers choisis d'un genre ('vehicule'), le plus récent d'abord, gardés d'une partie à l'autre.
Recents = { MAX = 12 }
function Recents.list(kind)
    local t = {}
    for v in (GetResourceKvpString('recents:' .. kind) or ''):gmatch('[^,]+') do t[#t + 1] = v end
    return t
end
function Recents.add(kind, value)
    local t = { tostring(value) }
    for _, v in ipairs(Recents.list(kind)) do
        if v ~= tostring(value) and #t < Recents.MAX then t[#t + 1] = v end
    end
    SetResourceKvp('recents:' .. kind, table.concat(t, ','))
end

Levels.root = function()
    local items = {}
    for _, s in ipairs(SECTIONS) do
        local available = Levels[s.id] ~= nil
        items[#items + 1] = {
            label = s.label,
            description = s.description,
            submenu = available and s.id or nil,
            locked = not available and 'bientôt' or nil,
        }
    end
    return { title = 'Menu admin', subtitle = 'Macca Games', items = items }
end

local is_open, mouse, searching = false, false, false
-- La pile : les noms des niveaux ouverts, du premier à celui qu'on voit ; et ce niveau, construit (ses fonctions).
local stack = {}
local current = nil

-- Le niveau `id` ('nom' ou 'nom:argument'), construit par son module.
local function build_level(id)
    local name, argument = id:match('^([^:]+):?(.*)$')
    local level = Levels[name] and Levels[name](argument ~= '' and argument or nil)
    return level or { title = id, items = {} }
end

-- Envoie à la page l'état complet : la pile, et le niveau visible sans ses fonctions.
local function send_state()
    local id = stack[#stack]
    current = build_level(id)
    local items = {}
    for i, item in ipairs(current.items) do
        items[i] = {
            index = i,
            type = item.type or 'button',
            label = item.label,
            description = item.description,
            trailing = item.trailing,
            locked = item.locked,
            disabled = item.disabled == true,
            submenu = item.submenu ~= nil,
            value = item.value,
            options = item.options,
            min = item.min,
            max = item.max,
            step = item.step,
            favorite = item.favorite and Favorites.has(item.favorite) or nil,
            keywords = item.keywords,
        }
        -- Une ligne qui peut être un favori le dit même quand elle ne l'est pas : la page propose alors F.
        if item.favorite and items[i].favorite == nil then items[i].favorite = false end
    end
    SendNUIMessage({
        action = 'state',
        stack = stack,
        level = { id = id, title = current.title, subtitle = current.subtitle, items = items },
    })
end

local function notify(text, failed)
    if text then
        SendNUIMessage({ action = 'result', text = tostring(text), failed = failed == true })
    end
end

-- Le résultat d'une action qui arrive plus tard (une création, dans un fil) : la même note que celle d'une action.
function Announce(text, failed)
    notify(text, failed)
end

-- Menu ouvert au clavier, le jeu garde ses entrées (0.1.6, 6/12/2026) : on marche, on conduit, on regarde à la souris,
--. Les touches du menu (flèches, Entrée, Retour arrière, Tab, F, Échap, F6, Alt) restent à
-- la page : le moteur ne les donne alors ni au jeu ni aux raccourcis. La recherche (Tab) et la souris (Alt) reprennent
-- tout le clavier : les lettres tapées ne font pas marcher le personnage.
local function sync_inputs()
    SetNuiFocusKeepInput(is_open and not mouse and not searching)
end

local function set_open(enabled)
    is_open = enabled
    if enabled then
        stack, mouse, searching = { 'root' }, false, false
        send_state()
    else
        stack, current = {}, nil
        SendNUIMessage({ action = 'close' })
    end
    -- Ouvert, le menu prend le clavier (flèches, Entrée, Retour arrière) ; Alt lui donne aussi la souris.
    SetNuiFocus(enabled, false)
    sync_inputs()
end

-- Le menu est coupé aux joueurs sans droits : F6 demande l'ouverture au serveur, qui
-- seul juge le droit (Config.right, bootstrap\sv_main.lua) ; le menu ne s'ouvre que sur son oui. Fermer ne demande
-- rien. Une demande sans réponse (le serveur redémarre) n'empêche pas d'en refaire une 5 s plus tard.
local requested_at = nil

RegisterCommand('adminmenu', function()
    if is_open then
        set_open(false)
    elseif not requested_at or GetGameTimer() - requested_at > 5000 then
        requested_at = GetGameTimer()
        TriggerServerEvent('macca-admin-menu:open')
    end
end, false)
RegisterKeyMapping('adminmenu', 'Ouvrir ou fermer le menu admin', 'keyboard', Config.key)

RegisterNetEvent('macca-admin-menu:open', function(allowed)
    requested_at = nil
    if allowed ~= true then
        print(('menu admin : refusé par le serveur (droit %s)'):format(Config.right))
        return
    end
    if not is_open then
        set_open(true)
        -- Les lieux mémorisés, à jour (ils ne partent qu'aux joueurs qui ont le droit).
        TriggerServerEvent('macca-admin-menu:places:request')
    end
end)

RegisterNUICallback('close', function(_, cb)
    set_open(false)
    cb('ok')
end)

RegisterNUICallback('mouse', function(_, cb)
    if is_open then
        mouse = not mouse
        SetNuiFocus(true, mouse)
        sync_inputs()
        SendNUIMessage({ action = 'mouse', active = mouse })
    end
    cb('ok')
end)

-- La page dit quand sa recherche s'ouvre ou se ferme.
RegisterNUICallback('search', function(data, cb)
    searching = type(data) == 'table' and data.active == true
    if is_open then sync_inputs() end
    cb('ok')
end)

-- Un geste de la page : choisir, changer, revenir. Un geste d'un niveau qui n'est plus visible est ignoré.
RegisterNUICallback('gesture', function(data, cb)
    cb('ok')
    if not is_open or not current or type(data) ~= 'table' or data.level ~= stack[#stack] then return end
    if data.action == 'back' then
        if #stack > 1 then
            table.remove(stack)
            send_state()
        end
        return
    end
    local item = current.items[tonumber(data.index) or 0]
    -- F : la ligne entre dans les favoris, ou en sort ; le niveau est reconstruit (une liste de favoris aussi).
    if data.action == 'favorite' then
        if item and item.favorite then
            Favorites.set(item.favorite, data.value == true)
            send_state()
        end
        return
    end
    if not item or item.locked or item.disabled then return end
    if data.action == 'select' and item.submenu then
        stack[#stack + 1] = item.submenu
        send_state()
        return
    end
    local handler = (data.action == 'change' and item.change) or item.action or item.change
    if type(handler) ~= 'function' then return end
    local ok, message = pcall(handler, data.value)
    if not ok then
        print(('erreur de « %s » : %s'):format(tostring(item.label), tostring(message)))
        notify('Échec : le détail est dans la console F8.', true)
    else
        notify(message)
    end
    -- Le niveau est reconstruit : ses valeurs et ses textes suivent l'action.
    send_state()
end)

-- Le serveur envoie les lieux mémorisés (au démarrage, puis à chaque changement).
RegisterNetEvent('macca-admin-menu:places', function(places)
    Places = type(places) == 'table' and places or {}
    if is_open then send_state() end
end)

AddEventHandler('onClientResourceStart', function(resource)
    if resource ~= GetCurrentResourceName() then return end
    TriggerServerEvent('macca-admin-menu:places:request')
    print(('prêt : %s ouvre le menu admin'):format(Config.key))
end)

-- La ressource arrêtée menu ouvert rend la main au jeu.
AddEventHandler('onClientResourceStop', function(resource)
    if resource == GetCurrentResourceName() and is_open then
        SetNuiFocusKeepInput(false)
        SetNuiFocus(false, false)
    end
end)
