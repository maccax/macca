-- Authors : Macca
-- Date    : 2026-12-15
-- Desc    : réglages de l'apparition (lus des deux côtés)

Config = {}

-- Apparaître tout seul à l'arrivée : la convar spawn_auto (posée par setr : 1 oui, par défaut ; 0 non), lue chez le
-- joueur ; une ressource peut aussi le couper par l'export setAutoSpawn et faire apparaître elle-même (spawnPlayer).

-- Les points d'apparition : un est tiré au hasard. x, y, z en mètres, heading en degrés.
-- Pas le point de réapparition du jeu (-2149.09, -5233.32) : le jeu y reprend le joueur et l'emmène à la prison
-- (essais 412 et 415, 16/12/2026).
Config.SpawnPoints = {
    { x = -2149.97, y = -5650.77, z = 5.84, heading = 0.0 },  -- la rue principale
}

-- Le personnage : nil garde celui du jeu ; sinon un modèle (« player_story000_01 » Jason, « player_story000_00 » Lucia).
Config.Model = nil

-- L'attente du sol sous le point, au plus, en millisecondes.
Config.GroundWaitMs = 5000

-- La veille après l'apparition, en millisecondes : le joueur ramené ailleurs par le jeu est renvoyé au point.
Config.WatchMs = 15000
