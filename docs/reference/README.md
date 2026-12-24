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

`status: stable` can be called today; `experimental` cannot yet. `confidence` says how sure we are of the page:
`verified`, `strong`, `probable` or `guess`.

To improve a page: change it and send a pull request, saying how you checked.

## Natives to find

`Unnamed_<number>` is a native whose name is unknown. On a server of your own PC, an experimental or unnamed native can be
tried by its name:

```lua
print(Macca.InvokeNative('Unnamed_14000', ped, Macca.ResultAsInteger()))
```

Found what it does? Open a "game function" issue with your script and what happened. Once checked, it takes its real name,
keeps its number, and its page is renamed.
