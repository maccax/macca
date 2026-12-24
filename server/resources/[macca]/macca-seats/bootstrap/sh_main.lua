-- Authors : Macca
-- Date    : 2026-12-17
-- Desc    : settings of the seats (read on both sides)

Config = {}

-- The language of the texts (locales/<language>.lua). nil: each player in that of their launcher; 'fr' or 'en': the same for everyone.
Config.Locale = nil

-- The keys, from seat 1 (the wheel) to seat 9: seat1 ... seat9, each one on its number key by default.
-- A key set to nil is not bound (the command stays, in the F8 console).
Config.Keys = { '1', '2', '3', '4', '5', '6', '7', '8', '9' }

-- One change of seat at most in that many milliseconds (holding a key does not repeat it).
Config.EveryMs = 500

-- The texts, by language (filled by locales/*.lua).
Locales = {}
