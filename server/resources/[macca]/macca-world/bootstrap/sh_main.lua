-- Authors : Macca
-- Date    : 2026-12-11
-- Desc    : réglages du monde commun (lus des deux côtés) ; les convars de config_sv.cfg les remplacent au démarrage

Config = {}

-- L'heure du jeu au démarrage du serveur (convar world_hour : 12 ou 12:30).
Config.Hour = '12'

-- Une minute du jeu en millisecondes réelles (convar world_minuteMs) : 2000 comme le jeu seul, 0 arrête l'heure.
Config.MinuteMs = 2000

-- La météo au démarrage (convar world_weather), un nom du jeu.
Config.Weather = 'AM_Sunny'

-- Les météos connues, pour l'aide de la commande « weather » (d'autres noms du jeu marchent aussi).
Config.Weathers = { 'AM_Sunny', 'AM_OVERCAST_LIGHT', 'AM_Fog', 'AM_Shower', 'AM_Rain', 'AM_Thunder_Storm' }

-- La densité des passants et des véhicules du jeu, en pour cent (convars world_pedDensity, world_vehicleDensity) :
-- 100 laisse celle du jeu, 0 un monde vide.
Config.PedDensity = 100
Config.VehicleDensity = 100

-- Le plus d'étoiles de recherche (convar world_maxWantedLevel) : 0, la police ne poursuit jamais personne ; -1, comme le jeu seul.
Config.MaxWantedLevel = 0

-- La radio de la police et le message « Crime signalé » (convar world_policeReports), et les renforts envoyés au joueur
-- (convar world_policeDispatch) : 1 comme le jeu, 0 coupés ; -1 suivent le plafond (coupés quand il vaut 0).
Config.PoliceReports = -1
Config.PoliceDispatch = -1

-- Les policiers dans les rues (convar world_randomCops) : 1 comme le jeu, 0 aucun.
Config.RandomCops = 1

-- Sans police du tout (convar world_police 0) : plafond 0, ni radio, ni renforts, ni policiers dans les rues.
Config.Police = 1

-- Le monde redit à tous les joueurs au plus tard tous les tant de millisecondes.
Config.ResendMs = 30000

-- Une nouvelle météo arrive en fondu sur tant de secondes.
Config.WeatherFadeSeconds = 15.0
