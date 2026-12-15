# macca-world

The same time, weather, population and police for every player. Any resource can drive it, or replace it.

| | |
|---|---|
| Settings (`config_sv.cfg`) | `world_hour`, `world_minuteMs`, `world_weather`, `world_pedDensity`, `world_vehicleDensity`, `world_maxWantedLevel` |
| Commands (right `command.<name>`) | `time 18:30`, `timescale 2000`, `weather AM_Rain`, `population 50 20`, `wanted 0` |
| Server exports | `SetTime(h, m)`, `GetTime()`, `SetTimeScale(ms)`, `SetWeather(name)`, `GetWeather()`, `SetDensity(peds, vehicles)`, `SetMaxWantedLevel(stars)` |

`world_maxWantedLevel` is the most wanted stars a player can get: 0 (the default) and the police never chase anyone, 1 to 6, or -1 to
leave it to the game.
