# Reference

| Folder | What is in it |
|---|---|
| [natives/](natives/) | the natives of the game, by category |
| [functions/](functions/) | the functions of Macca |
| [compat/](compat/) | the functions of the previous game kept for converted scripts, in `macca-compat.dll`: what the game has nothing for |
| [game-events/](game-events/) | the events of the game: damage, boarding a vehicle, camera fades... |
| [events/](events/) | the events Macca sends to resources (a resource starting, a player joining...) |
| [convars/](convars/) | the server settings, set in the `.cfg` files or at the console |
| [commands/](commands/) | the commands of the server console, of the F8 consoles (the game's and the launcher's) and of the `.cfg` files |
| [types.md](types.md) | the types used in signatures |
| [controls.md](controls.md) | the names of the controls, for `IsControlPressed` and the like |
| [screen-filters.md](screen-filters.md) | the filters of the whole picture (night vision, security camera, drunk...), for `SetTimecycleModifier` |
| [weapon-presets.md](weapon-presets.md) | the weapons as the characters of the game carry them: their pieces, for `GiveWeaponToPed` |
| [vehicle-parts.md](vehicle-parts.md) | the parts of a vehicle: the names of the categories, for `GetVehicleModsByCategory` |
| [explosions.md](explosions.md) | the kinds of explosion, their damage and their radius, for `AddExplosion` |
| [relationship-groups.md](relationship-groups.md) | the groups of characters and how they see each other, for `SetPedRelationshipGroupHash` |
| [radio-stations.md](radio-stations.md) | the radio stations, by name |
| [walk-styles.md](walk-styles.md) | the ways of walking and running (drunk, limping, sneaking...), for `SetPedDesiredLocoMotionType` |
| [camera-shakes.md](camera-shakes.md) | the shakes of the camera, for `ShakeGameplayCam` and `ShakeCam` |
| [weapon-loadouts.md](weapon-loadouts.md) | what the characters of the game carry, for `GiveWeaponCollectionToPed` |
| [particle-effects.md](particle-effects.md) | smoke, sparks, fire, water and dust, for `StartParticleFxLoopedAtCoord` and the like |
| [scenarios.md](scenarios.md) | what a character can be set to do (lean, sit, smoke...), for `TaskStartScenarioInPlaceHash` |
| [map-icons.md](map-icons.md) | the icons of the map, for `SetBlipSprite` |
| [combat-profiles.md](combat-profiles.md) | how the characters of the game fight, for `SetPedCombatInfo` |
| [interface-sounds.md](interface-sounds.md) | the sounds of the menus, the phone and the cash machines, for `CreateSound` |
| [pictures.md](pictures.md) | the pictures that a script can draw, for `DrawSpriteUv` |
| [vehicles.md](vehicles.md) | the vehicles, their speed and their marks, for `CreateVehicle` |
| [weapons.md](weapons.md) | the weapons, for `GiveWeaponToPed` |
| [characters.md](characters.md) | the characters and the animals, for `CreatePed` |
| [map-layers.md](map-layers.md) | the layers of the world, for `RequestIpl` |
| [world-states.md](world-states.md) | the places that change all at once, for `RequestWorldState` |
| [doors.md](doors.md) | the doors of the map, for `GetDoorIdFromHash` |
| [bones.md](bones.md) | the bones of a person, a car and a weapon: where to put an object in a hand |
| [values.md](values.md) | moods, crimes, ways of shooting...: what sixteen functions choose from |
| [numbers.md](numbers.md) | what a number means: settings of a character, fighting, driving, the doors of a car... |
| [weather.md](weather.md) | the kinds of weather, for `SetWeatherType` |
| [pickups.md](pickups.md) | what a player picks up by walking over it, for `CreatePickup` |
| [interface-colours.md](interface-colours.md) | the colours of the menus and the display, for `GetColorFromName` |
| [music.md](music.md) | the pieces of music, for `TriggerMusicEventWithHash` |
| [materials.md](materials.md) | what the ground and the walls are made of, for `GetShapeTestResultIncludingMaterial` |
| [movies.md](movies.md) | the movies: adverts, television, arcade games, for `SetBinkMovie` |
| [interiors.md](interiors.md) | the flats, houses, shops and garages one can go in, for `GetInteriorAtCoords` |
| [interior-sets.md](interior-sets.md) | what can be put in them: furniture, walls, things, for `ActivateInteriorEntitySet` |

`status: stable` can be called today; `experimental` cannot yet. `confidence` says how sure we are of the page:
`verified`, `strong`, `probable` or `guess`.

To improve a page: change it and send a pull request, saying how you checked.

## Natives to find

`Unnamed_<number>` is a native whose name is unknown. An experimental or unnamed native can be tried by its name on a server
of your own PC, once you have allowed it: set the environment variable `MACCA_LUA_NATIVES_EXPLORATION` to `1`, then start
Macca. Anywhere else it is refused.

```lua
print(Macca.InvokeNative('Unnamed_14000', ped, Macca.ResultAsInteger()))
```

Found what it does? Open a "game function" issue with your script and what happened. Once checked, it takes its real name,
keeps its number, and its page is renamed.
