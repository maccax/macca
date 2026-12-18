-- Authors : Macca
-- Date    : 2026-12-17
-- Desc    : réglages du changement de place (lus des deux côtés)

Config = {}

-- La langue des textes (locales/<langue>.lua) : 'fr' ou 'en'.
Config.Locale = 'fr'

-- Les touches, de la place 1 (le volant) à la place 9 : seat1 … seat9, chacune sur sa touche des chiffres par défaut.
-- Une touche à nil n'est pas posée (la commande reste, à la console F8).
Config.Keys = { '1', '2', '3', '4', '5', '6', '7', '8', '9' }

-- Un changement de place au plus tous les tant de millisecondes (une touche tenue ne le refait pas).
Config.EveryMs = 500

-- Les textes, par langue (locales/*.lua les remplissent).
Locales = {}
