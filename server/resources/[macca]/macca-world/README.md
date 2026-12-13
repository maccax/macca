# macca-world

The same time, weather and population for every player. Any resource can drive it, or replace it.

| | |
|---|---|
| Settings (`config_sv.cfg`) | `world_hour`, `world_minuteMs`, `world_weather`, `world_pedDensity`, `world_vehicleDensity` |
| Commands (right `command.<name>`) | `time 18:30`, `timescale 2000`, `weather AM_Rain`, `population 50 20` |
| Server exports | `SetTime(h, m)`, `GetTime()`, `SetTimeScale(ms)`, `SetWeather(name)`, `GetWeather()`, `SetDensity(peds, vehicles)` |
