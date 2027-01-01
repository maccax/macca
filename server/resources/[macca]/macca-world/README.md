# macca-world

The same time, weather and police for every player, and the density of the population. Any resource can drive it, or replace it.

| | |
|---|---|
| Settings (`config_sv.cfg`) | `world_hour`, `world_minuteMs`, `world_weather`, `world_maxWantedLevel`, `world_policeReports`, `world_policeDispatch`, `world_randomCops`, `world_police` |
| Commands (right `command.<name>`) | `time 18:30`, `timescale 2000`, `weather AM_Rain`, `population 50 20 [parked]`, `wanted 0`, `police 0` |
| Server exports | `SetTime(h, m)`, `GetTime()`, `SetTimeScale(ms)`, `SetWeather(name)`, `GetWeather()`, `SetDensity(peds, vehicles, parked)`, `SetMaxWantedLevel(stars)`, `SetPolice(bool)`, `SetPoliceReports(bool)`, `SetPoliceDispatch(bool)`, `SetRandomCops(bool)`, `GetPolice()` |

**A weather of its own, for one player** (a scene, a photo): a client script sets it (`SetWeatherType`, then `SetWeatherTypeFrozen(true)`), and it
stays as long as the script keeps it. `ClearWeatherTypePersist()` gives it back: the weather of the server returns, within a second most of
the time.

`world_maxWantedLevel` is the most wanted stars a player can get: 0 (the default) and the police never chase anyone, 1 to 6, or -1 to
leave it to the game.

`world_policeReports` (the police radio and the "crime reported" message) and `world_policeDispatch` (the backup sent to the
player): 1 as in the game, 0 off, -1 (the default) follows the ceiling, so they are off when it is 0. `world_randomCops`: 1 for
police officers in the streets, 0 for none. `world_police 0` removes the police entirely, whatever the other settings.

The density of the population is one family of settings in `config_cl.cfg`: `population_pedDensity`,
`population_vehicleDensity` and `population_parkedVehicleDensity`, from 0 to 1, set by each player's bridge (0: none at all).
The `population` command and the `SetDensity` export write them, in percent; parked vehicles only change when the third number is given. The older
`world_pedDensity` and `world_vehicleDensity` are still read and written as `population_*Density`.

Its texts are in English and French (`locales/`, one file for each language): a player reads the language of their launcher, the console of the server
follows [`server_locale`](https://github.com/maccax/macca/blob/main/docs/reference/convars/server_locale.md).
