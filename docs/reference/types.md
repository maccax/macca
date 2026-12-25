# Types

How to read the signature of a function or a native. It gives the arguments in the order of the call, each with its type, then what you get back:

```text
GetSafeCoordForPed(position: vector3, pavementFilter: boolean, nodeFlags: integer): (boolean, vector3)
```

```lua
local found, at = GetSafeCoordForPed(GetEntityCoords(PlayerPedId()), true, 0)
```

- **An argument you leave out** is worth its default when the signature gives one (`enabled: boolean = true`), and otherwise zero, `false` or nothing. That is fine for the options at the end of
  the list, not for an entity. To write the next argument and keep a default, put `nil` in its place.
- **Several results** are written between parentheses, and come one after the other.
- An argument of the wrong type is an error at your line, and the message names the argument.
- **Angles are in degrees**, distances in metres, speeds in metres per second, unless the page says otherwise.

| Type | What you give | What you get |
|---|---|---|
| `Entity`, `Ped`, `Vehicle`, `Object` | the number that a function gave you. A number you made up is an error | a number, the same each time for the same entity; `0` when there is none. It is only good in this game (see [Network IDs](../scripting/lua-api.md#network-ids)), and an entity can go: `DoesEntityExist(entity)` |
| `Blip`, `Cam`, `Pickup`, `Group`, `Perschar`, `ScenarioPoint` | the same, for a blip, a camera, a pickup... | the same |
| `PlayerId` | on the client, the index of a player: `PlayerId()` is you, `GetActivePlayers()` gives everyone. On the server, their number, which can also be a text | |
| `vector3` | a `vector3`, or three numbers in a row: `120.0, -40.0, 8.0`. A `vector2` has a `z` of 0, a `vector4` loses its `w`. A plain table is refused | one `vector3`: `at.x`, `at.y`, `at.z` |
| `number` | a number. The game keeps about seven digits of it | a number |
| `integer`, `uint32` | a whole number | a whole number, never negative for a `uint32` |
| `int64` | a whole number, or a text: `'0xE527E53C6FD1A159'` | a whole number, or this text when it is too large for Lua to keep it exact (beyond 2^53) |
| `boolean` | `true` or `false`. A whole number works too: `0` is false | `true` or `false` |
| `Hash` | a name, `'akane'`, or its hash, `GetHashKey('akane')` | the hash, as `GetHashKey` gives it |
| `Hash64` | a name, `'blips'`, or its number as a text, `'0x6D1CC0F2D54799BB'` | |
| `Model` | the same, for a model | the hash of the model: compare it with `GetHashKey('akane')`. A model without a known name gives a text, `'0x...'`, that you can give back as it is |
| `string` | a text | a text, or `nil` |
| `Hash[]`, `Ped[]`, `string[]`... | a list, from 1; 1,024 at most | a list, from 1 |
| `bytes[N]` | a table, when the page lists its fields. Otherwise a text of at most N bytes made with `string.pack`; what is missing is zero | a text of N bytes, to read with `string.unpack` |
| `table` | a table with the fields that the page gives | a table, or a list from 1 |
| `function` | a function, that Macca calls back | |
| `any` | any value | any value |
| `void` | | nothing |

- `Hash?` can be `nil`. `integer|string` is one or the other. `...` is as many values as you like.
- `ModelEntry`, `PlaceEntry`, `ParkingSpot`, `DoorEntry`, `WeaponComponent`, `WeaponFinishZone`, `WeaponFinish` and `ClothesEntry` are described by [GetModelCatalog](functions/GetModelCatalog.md),
  [GetPlaceCatalog](functions/GetPlaceCatalog.md), [GetParkingSpots](functions/GetParkingSpots.md), [GetDoors](functions/GetDoors.md), [GetWeaponComponents](functions/GetWeaponComponents.md),
  [GetWeaponFinishZones](functions/GetWeaponFinishZones.md), [GetWeaponFinishes](functions/GetWeaponFinishes.md) and [GetClothesCatalog](functions/GetClothesCatalog.md); a `Promise` by
  [the guide](../scripting/lua-api.md#promises).
- A page marked `experimental` can use other words (`pointer`, `output buffer`, `managed object`...): they say what was read so far, and that function cannot be called yet.
- To call a native by hand, with `Macca.InvokeNative` and its markers: [the guide](../scripting/lua-api.md#low-level-call).
