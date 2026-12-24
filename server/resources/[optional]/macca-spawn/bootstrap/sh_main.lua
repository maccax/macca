-- Authors : Macca
-- Date    : 2026-12-15
-- Desc    : settings of the spawn (read on both sides)

-- The texts: English is in the code, another language in locales/. A player reads that of their launcher; the console of the server, that of server_locale.
Locales = {}
local words
function T(text)
    if not words then
        local language = IsDuplicityVersion() and GetConvar('server_locale', 'en') or GetPlayerLanguage and GetPlayerLanguage() or 'en'
        words = Locales[language:sub(1, 2)] or {}
    end
    return words[text] or text
end

Config = {}

-- Spawning on arrival: the convar spawn_auto (set with setr: 1 yes; 0 no, the default), read on the side of the player; a resource
-- can also turn it off with the export setAutoSpawn, and spawn the player itself (spawnPlayer).

-- The spawn points: one is drawn. x, y, z in metres, heading in degrees.
-- Not the point where the game itself brings a player back (-2149.09, -5233.32): the game takes the player over there and leads them
-- to the prison.
Config.SpawnPoints = {
    { x = -2149.97, y = -5650.77, z = 5.84, heading = 0.0 },  -- the main street
}

-- The character: nil keeps the one of the game; otherwise a model ("player_story000_01" Jason, "player_story000_00" Lucia).
Config.Model = nil

-- How long to wait for the ground under the point, at most, in milliseconds.
Config.GroundWaitMs = 5000

-- How long to watch after the spawn, in milliseconds: a player the game moves elsewhere is sent back to the point.
Config.WatchMs = 15000

-- How long to wait for the camera near the player, at most, in milliseconds: when the spawn came too soon after the connection, the
-- camera of the game stayed where the save had left it until somebody touched the mouse.
Config.CameraWaitMs = 30000
