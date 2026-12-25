# What the game can hold

The game sets aside a fixed number of places for each kind of thing, when it starts. Past that number, most functions give you `0` or `-1` and the game goes on. A few places are precious: when they run
out, the game itself needs one and closes. Macca keeps a margin there, and tells your script before that happens.

All the resources of a player share these places, and so does the game: your server should stay well below.

| What | At the same time | Past that |
|---|---|---|
| Everything scripts create: objects, characters, vehicles, pickups, weapons on the ground | 9,900 | the function gives `0`, the console says why |
| Characters around a player, the other players and those of the street included | 150 | `CreatePed` waits for a place, then gives `0` |
| Vehicles around a player, parked and driving ones of the street included | about 280, of which about 170 created by scripts, for all the resources and all the players nearby | `CreateVehicle` gives `0`, the console says why |
| Models of vehicles loaded together ([RequestModel](../reference/functions/RequestModel.md)) | 420, more than the game has | |
| Icons on the map ([BlipAddForCoords](../reference/natives/MAP/BlipAddForCoords.md) and the others) | about 2,400 | `0` |
| Volumes ([CreateVolumeByHash](../reference/natives/VOLUME/CreateVolumeByHash.md)) | about 700 | `-1` |
| Marks on the ground ([AddDecal](../reference/natives/GRAPHICS/AddDecal.md)) | about 2,400 | `0` |
| Paths asked for ([NavmeshRequestPath](../reference/natives/PATH/NavmeshRequestPath.md)) | 8, eleven to twenty-four per second in all | `-1` |
| Sets of entities ([CreateItemSet](../reference/natives/ITEMSETS/CreateItemSet.md)) | 300 | an error: the game would close |
| Doors asked for ([GetDoorIdFromHash](../reference/natives/OBJECT/GetDoorIdFromHash.md)) | 500 | an error: the game would close |
| Relationship groups ([AddRelationshipGroup](../reference/natives/GROUP/AddRelationshipGroup.md)) | about 230 | an error |
| Pickups ([CreatePickup](../reference/natives/OBJECT/CreatePickup.md)) | 200 | `0` |
| Markers of one frame ([DrawMarker](../reference/functions/DrawMarker.md)) | 128 | `false` |
| Looped effects ([StartParticleFxLoopedAtCoord](../reference/natives/GRAPHICS/StartParticleFxLoopedAtCoord.md)) | 128 | `0` |
| Sounds you hold ([CreateSound](../reference/natives/AUDIO/CreateSound.md)) | 99 | `-1` |
| Sets of audio scenes ([RequestAudioSceneSet](../reference/natives/AUDIO/RequestAudioSceneSet.md)) | 3 | `-1` |
| Sequences of orders ([OpenSequenceTask](../reference/natives/TASK/OpenSequenceTask.md)) | 96 | `0` |
| Obstacles for walkers ([AddNavmeshBlockingObject](../reference/natives/PATH/AddNavmeshBlockingObject.md)) | 64 | `-1` |
| Areas without scenarios ([AddScenarioBlockingVolume](../reference/natives/PED/AddScenarioBlockingVolume.md)) | 40 | `-1` |
| Cameras ([CreateCameraWithParams](../reference/natives/CAM/CreateCameraWithParams.md)) | 29 | `-1` |
| Rays whose answer you have not read yet ([StartShapeTestLosProbe](../reference/natives/SHAPETEST/StartShapeTestLosProbe.md)) | 10 | `0` |

## Good habits

- **Give back what you take**: `DeleteEntity`, `RemoveBlip`, `ReleaseSound`, `DestroyCam`... A resource that stops gives everything back by itself, except the vehicles,
  characters and objects it created for this player only: delete those in `onResourceStop`.
- **Create what is near the player.** A place decorated with 600 objects does not need them all when nobody is there: create them when a player comes within 200 metres, delete them when they leave. Better
  still, put them on the server with `CreateObject` in a server script: each player only gets the 400 nearest.
- **Test the answer.** `0` or `-1` is not an entity: check it before using it.

Measured in game on 25/12/2026, all places filled, then a walk through the city.
