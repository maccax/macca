-- Authors : Macca
-- Date    : 2026-12-11
-- Desc    : settings of the shared world (read on both sides); the convars of config_sv.cfg replace them at the start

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

-- The time of the game when the server starts (convar world_hour: 12 or 12:30).
Config.Hour = '12'

-- A minute of the game in real milliseconds (convar world_minuteMs): 2000 as in the game, 0 stops the clock.
Config.MinuteMs = 2000

-- The weather at the start (convar world_weather), a name of the game.
Config.Weather = 'AM_Sunny'

-- The known weathers, for the help of the "weather" command (other names of the game work too).
Config.Weathers = { 'AM_Sunny', 'AM_OVERCAST_LIGHT', 'AM_Fog', 'AM_Shower', 'AM_Rain', 'AM_Thunder_Storm' }

-- The most wanted stars (convar world_maxWantedLevel): 0, the police never chase anyone; -1, as in the game.
Config.MaxWantedLevel = 0

-- The police radio and the "crime reported" message (convar world_policeReports), and the backup sent to the player
-- (convar world_policeDispatch): 1 as in the game, 0 off; -1 follow the most stars (off when it is 0).
Config.PoliceReports = -1
Config.PoliceDispatch = -1

-- Police officers in the streets (convar world_randomCops): 1 as in the game, 0 none.
Config.RandomCops = 1

-- No police at all (convar world_police 0): no stars, no radio, no backup, no officer in the streets.
Config.Police = 1

-- The world is told again to every player at least once in that many milliseconds.
Config.ResendMs = 30000

-- A new weather fades in over that many seconds.
Config.WeatherFadeSeconds = 15.0
