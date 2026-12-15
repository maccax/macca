-- La ligne est perpendiculaire à la direction (nx, ny), unitaire et horizontale.
-- Le centre de la voiture doit la franchir dans le bon sens et entre les bornes.
function Passage(ligne, a, b)
    if not a or a.voiture ~= b.voiture or a.mandat ~= b.mandat or b.seq <= a.seq then return end
    local dt = b.us - a.us
    if dt <= 0 then return end
    local p, q = a.pos, b.pos
    local dx, dy, dz = q.x - p.x, q.y - p.y, q.z - p.z
    local trajetMax = ligne.vitesseMax * dt / 1000000
    if dx * dx + dy * dy + dz * dz > trajetMax * trajetMax then return end
    local x, y = p.x - ligne.x, p.y - ligne.y
    local avant = x * ligne.nx + y * ligne.ny
    local avance = dx * ligne.nx + dy * ligne.ny
    if avant >= 0 or avant + avance < 0 then return end
    local t = -avant / avance
    local cote = (y + dy * t) * ligne.nx - (x + dx * t) * ligne.ny
    if math.abs(cote) > ligne.demiLargeur or math.abs(p.z + dz * t - ligne.z) > ligne.demiHauteur then return end
    -- Le segment traverse bien la porte, mais le trou ne permet pas de le dater.
    -- Un rebond suivi d'un second passage ne doit pas alors décider du vainqueur.
    if dt > ligne.intervalleUs then return nil, 'course-a-revoir-intervalle-us-' .. dt end
    return a.us + math.floor(dt * t + 0.5)
end

-- Décider avant l'arrondi. Un delta positif correspond à une avance mesurée de B.
-- Si l'écart est trop petit pour trancher, ne proclamer ni victoire ni égalité.
function VerdictCourse(a, b, margeUs)
    local delta = a - b
    if margeUs > 0 and math.abs(delta) <= margeUs then
        return 'course-a-revoir-delta-us-' .. delta
    end
    local ecart = math.floor(math.abs(delta) / 1000 + 0.5)
    local gagnant = ecart == 0 and 0 or (delta < 0 and 1 or 2)
    return 'course-resultat-' .. gagnant .. '-ecart-ms-' .. ecart
end

local function advance(p, sample, startUs, line)
    local before = p.avant
    if not p.parti then
        local a, b = p.grille.pos, sample.pos
        local distance2 = (a.x-b.x)^2 + (a.y-b.y)^2 + (a.z-b.z)^2
        -- 75 cm de tolérance sur la grille, puis le trajet possible depuis le signal.
        local max = 0.75 + line.vitesseMax * math.max(0, sample.us - startUs) / 1000000
        if distance2 > max * max then
            if sample.us < startUs - 20000 then return 'course-faux-depart' end
            return 'course-grille-a-revoir'
        end
        if sample.us >= startUs then
            if sample.us - before.us > line.intervalleUs then return 'course-grille-a-revoir' end
            p.parti = true
        end
    end
    p.avant = sample
    if p.parti then
        local passage, review = Passage(line, before, sample)
        if review then
            p.review = review
            return review
        end
        if passage and passage < startUs then return 'course-grille-a-revoir' end
        p.arrivee = passage
    end
end

-- La lecture du monde livre seulement la dernière pose. Garder celles déjà vues
-- en avance jusqu'à leur date, sinon une nouvelle pose efface le passage précédent.
function ReleveCourse(p, sample, startUs, nowUs, line)
    if p.review then return p.review end
    if p.arrivee then return end
    if sample and (sample.voiture ~= p.grille.voiture or sample.mandat ~= p.grille.mandat) then
        return 'course-annulee-volant'
    end
    local queue = p.pending
    while queue and queue[1] and queue[1].us <= nowUs do
        local message = advance(p, table.remove(queue, 1), startUs, line)
        if message or p.arrivee then return message end
    end
    if not sample then return end
    local latest = queue and queue[#queue] or p.avant
    if sample.seq <= latest.seq or sample.us <= latest.us then return end
    if sample.us <= nowUs then return advance(p, sample, startUs, line) end
    -- 250 ms d'avance à 120 Hz. Ne jamais trancher sur une file tronquée.
    if not queue then queue = {} p.pending = queue end
    if #queue >= 32 then return 'course-grille-a-revoir' end
    queue[#queue+1] = sample
end
