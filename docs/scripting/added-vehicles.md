# Your own vehicles

A vehicle of the game with your paint, your wheels, other sounds, another way to drive, under a name of its own: a resource can add as many as the game has room for. The vehicle it comes from stays as it is, and no file of the game is sent.

Put a list in the `stream` folder of your resource. Nothing to declare in the manifest.

```
my-garage/
├── manifest.lua
├── client.lua
└── stream/
    └── vehicles.json
```

```json
{
  "format": 1,
  "vehicles": {
    "pink_comet": { "like": "cometretro", "paint": "#ff2878", "rim": "rim_street_025", "sounds": "banshee", "handling": "banshee" },
    "my_dump": { "like": "dump" }
  }
}
```

Then it is a vehicle like any other, for you and for every player:

```lua
-- client.lua
RegisterCommand('comet', function()
    local ped = PlayerPedId()
    local car = CreateVehicle('pink_comet', GetEntityCoords(ped), GetEntityHeading(ped), true, false)
    TaskWarpPedIntoVehicle(ped, car, -1)
end)
```

| | |
|---|---|
| `like` | the vehicle of the game it comes from. Whatever the list does not say is the same as this one |
| `paint` | its paint, as you see it on your screen |
| `finish` | how that paint shines: `gloss`, `metallic`, `satin` or `matte`. `gloss` and `metallic` look almost the same, `satin` and `matte` spread the light. Goes with `paint`. Without it, the finish of the vehicle it comes from |
| `title`, `make` | the name and the maker that the game shows when a player gets in. 60 characters at most, without `~` |
| `rim`, `tyre` | a rim and a tyre of the game, by the name of their model |
| `sounds` | the vehicle of the game that lends its sounds |
| `handling` | the vehicle of the game that lends the way it drives |
| `seats` | the vehicle of the game that lends its seats, and the way people get in and sit. See below |
| `tuning` | what changes in the way it drives. See below |
| `zones` | the material and the colour of parts of its body: a seat, a trim, a carpet. See below |

Its name: small letters without accents, digits and `_`, a letter first, 40 at most. Start it with something of your own (`my_`), so that two resources never use the same.

## The way it drives

It starts from the vehicle it comes from, or from the one named in `handling`. `tuning` says what changes, and only that:

```json
"handling": "banshee",
"tuning": { "power": 1.3, "top_speed": 1.1, "brakes": 1.2, "raise": -0.02 }
```

| | |
|---|---|
| `mass`, `power`, `top_speed`, `brakes`, `handbrake`, `grip`, `steering` | a share of the original: 1 is the same, 1.3 is thirty percent more |
| `raise` | how much higher the body sits, in metres, below zero to lower it |
| `front_drive` | the share of the engine that goes to the front wheels: 0 the rear wheels drive, 0.5 all of them, 1 the front ones |

`power` is the strength of the engine, `top_speed` the speed its gearbox is made for: a longer gearbox without more strength does not make a vehicle faster.

## Its seats, and how people get in

`seats` names a vehicle of the game. Yours takes its plan: how many seats, which door leads to each, how people climb in and how they sit. A sedan can seat two like a sports car:

```json
"my_coupe": { "like": "asterope2", "seats": "banshee" }
```

A seat needs two things: the plan has it, and the body has its bone (`seat_dside_f`, `seat_pside_f`, `seat_dside_r`, `seat_pside_r` on a car, `seat_f` and `seat_r` on a motorcycle).

- To **take a seat away**, borrow a plan without it, or leave its bone out of a [body of your own](#a-shape-of-its-own).
- To **add one**, the plan must have it and your body must have its bone, where the person sits.

Borrow from the same sort of vehicle: road, two wheels, boat, plane, helicopter or rail. The console says so when it is not.

## Seats, trims, carpets

Each part of a body bears a number, its zone. A zone can take a material of the game, a colour, a finish, or several of them:

```json
"zones": {
  "46": { "matter": "4f24ef88", "colour": "#d9c29a" },
  "57": { "colour": "#0d0d0d", "finish": "matte" }
}
```

`matter` is the key of a material of the game, eight digits. `finish` takes the same words as above, or the key of a finish of the game, eight digits too; a material without one keeps its own. Several parts can share a number: they change together. A zone that you do not name stays as it was.

## A shape of its own

Without anything else, it has the body of the vehicle it comes from. To give it another one, put its three files next to the list, named after your vehicle: `pink_comet_hi.zft` (seen from close), `pink_comet_mid.zft` and `pink_comet.zft` (seen from afar). The three, or none.

When this body is another vehicle altogether, and not the one of the game with changes, say so with `"own_body": true`: the bumpers, the spoilers and the skirts of the vehicle it comes from are no longer put on it.

Its lamps are rarely where the vehicle it comes from has them. `lights` says how far each one moved, by its bone, in metres (to the right, forward, up): `"lights": { "taillight_l": [-0.187, 0.35, -0.067] }`. Without it, the glow of the lamps stays where the vehicle of the game has its own.

## Good to know

- Your scripts can use them from their first line, on the client and on the server. The game takes a vehicle a moment after the player is in the world: `CreateVehicle` and `RequestModel` wait for it,
  and `IsModelInCdimage('pink_comet')` says `true` once it is there. A player already there when your resource starts gets them too.
- `IsModelAVehicle`, `GetAllVehicleModels` and `GetModelCatalog('vehicles')` know them: a menu that lists the vehicles shows yours, in the category of the vehicle it comes from.
- Yours always comes out the same: the plain one, as it leaves the factory. The game has several versions of its own vehicles and picks one each time. Parts are put on it in a workshop, with `SetVehicleMod`.
- A workshop still works: a script that paints the vehicle with `SetVehicleMod` replaces your `paint`. Your `zones` stay.
- The game keeps them until the player leaves: a list changed while they are playing is read the next time they join.
- The game has a fixed number of places for vehicles, shared by all the resources. When there is none left, the vehicle is not there, `IsModelInCdimage('pink_comet')` says `false`, and the F8 console of the player says why.
- Two resources with a vehicle of the same name: the one whose name comes first in the alphabet wins, the same for every player, and the console says so.
- A list with a mistake: none of the vehicles of this resource is sent, and the console says which file and which line. The rest of the resource starts.
- A player whose Macca is older than 0.8.5 joins without an error, and does not have these vehicles: check with `IsModelInCdimage` before you create one.
