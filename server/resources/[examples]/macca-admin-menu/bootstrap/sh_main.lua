-- Authors : Macca
-- Date    : 2026-12-06
-- Desc    : les réglages du menu admin, lus des deux côtés

Config = {
    -- La touche par défaut du menu (RegisterKeyMapping).
    key = 'F6',
    -- À la manette : le bouton à tenir, puis celui qui ouvre. Seuls, ils restent au jeu.
    pad_hold = 'RB',
    pad_open = 'DPAD_LEFT',
    -- Téléportation : la distance d'« Avancer » et la hauteur de « Monter », en mètres.
    forward = 50.0,
    up = 20.0,
    -- Le nombre de lieux mémorisés.
    places = 10,
    -- Le droit qui ouvre le menu et ses actions sur le serveur (le menu est coupé aux
    -- joueurs sans droits). Celui de la commande adminmenu : « add_ace group.admin command allow » le donne avec toutes
    -- les commandes, « add_ace <groupe> command.adminmenu allow » le donne seul.
    right = 'command.adminmenu',
}
