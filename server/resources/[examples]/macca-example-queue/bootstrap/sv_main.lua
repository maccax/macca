-- Authors : Macca
-- Date    : 2026-12-23
-- Desc    : réglages de la file d'attente (côté serveur seulement : aucun joueur ne les reçoit)

Config = {}

-- Qui passe devant : le premier droit que le joueur a lui donne sa priorité, la plus grande d'abord. Sans aucun : 0, l'ordre d'arrivée.
-- Dans permissions.cfg, pour un groupe : add_ace group.admin queue.staff allow
-- ou pour un seul joueur :               add_ace identifier.macca:<son identifiant> queue.friend allow
Config.Priorities = {
    { right = 'queue.staff', priority = 100 },
    { right = 'queue.friend', priority = 10 },
}

-- Après une coupure, sa place de jeu, ou son rang dans la file, l'attend ce temps (en secondes).
Config.KeepSeconds = 60

-- Les textes, par langue (locales/*.lua les remplissent) ; l'anglais pour les autres.
Locales = {}
