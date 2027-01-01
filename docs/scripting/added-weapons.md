# Your own weapons

A weapon of the game that hits harder, shoots straighter or carries another name: a resource can add as many as it wants, next to those of the game. The weapon it comes from stays as it is, and no file of the game is sent.

Put a list in the `stream` folder of your resource. Nothing to declare in the manifest.

```
my-armoury/
├── manifest.lua
├── client.lua
└── stream/
    └── weapons.json
```

```json
{
  "format": 1,
  "weapons": {
    "my_rose_pistol": {
      "like": "weaponspec_pistol_polymer_default",
      "title": "Rosé",
      "tuning": { "damage": 2, "spread": 0.5 }
    }
  }
}
```

Then it is a weapon like any other, for you and for every player:

```lua
-- client.lua
RegisterCommand('rose', function()
    GiveWeaponToPed(PlayerPedId(), 'my_rose_pistol', 60, false, true)
end)
```

| | |
|---|---|
| `like` | the weapon of the game it comes from: its name, or its eight digits. [GetModelCatalog](../reference/functions/GetModelCatalog.md)`('weapons')` gives both. Its sounds, its ammunition and its picture are the same, and its shape too without a `model` |
| `title` | the name the game shows. Without it, the name of the weapon it comes from, in the language of the player |
| `tuning` | what changes, from the original: `1` changes nothing, `2` doubles, `0.5` halves |
| `parts` | the parts and the colours it is born with: [a list of names](#its-parts) |
| `model` | a body of your own: [the name of a `.zdr` file](#a-body-of-your-own) of the `stream` folder |

Its name: small letters without accents, digits and `_`, a letter first, 40 at most. Start it with something of your own (`my_`), so that two resources never use the same.

## What you can tune

| | from ... to | |
|---|---|---|
| `damage` | 0 to 20 | what a bullet or a blow takes away |
| `headshots` | 0 to 20 | on top of that, when it hits the head |
| `vehicles` | 0 to 50 | on top of that, against a vehicle |
| `range` | 0.05 to 10 | how far a shot goes |
| `spread` | 0 to 10 | how far bullets stray when a player shoots: below `1`, more of them land on the aim. Characters of the game barely use it: they aim with their own skill, see [SetPedAccuracy](../reference/natives/PED/SetPedAccuracy.md) |
| `shake` | 0 to 10 | how much the screen shakes at each shot |

## Its parts

The same as the original: a scope, a silencer, a longer magazine or a colour from [GetWeaponComponents](../reference/functions/GetWeaponComponents.md) and [GetWeaponFinishes](../reference/functions/GetWeaponFinishes.md) fits yours too.

```lua
GiveWeaponToPed(PlayerPedId(), 'my_rose_pistol', 60, false, true, { 'weaponmod_pistol_polymer_muzzle_suppressor_01', 'weaponmod_pistol_polymer_mag_extended_01' })
```

To have them on the weapon each time, whoever gives it, write them in `parts`: 32 names at most.

```json
"my_rose_pistol": {
  "like": "weaponspec_pistol_polymer_default",
  "title": "Rosé",
  "parts": ["weaponmod_pistol_polymer_muzzle_suppressor_01", "weaponmod_pistol_polymer_mag_extended_01"]
}
```

The other places keep what the original has: even with a frame of your choice, or with one of the sets of the game that leave a place empty. What a script asks for goes first, in the same place. The console of the server names a part that does not fit the weapon: not every weapon is painted in the same places, [GetWeaponFinishZones](../reference/functions/GetWeaponFinishZones.md) gives those of each.

## A body of your own

`model` gives the weapon a body you made: the frame of a pistol, the receiver of a rifle, or the whole of a melee weapon in one piece.

```
stream/
├── weapons.json
└── my_rose_body.zdr
```

```json
"my_rose_pistol": {
  "like": "weaponspec_pistol_polymer_default",
  "title": "Rosé",
  "model": "my_rose_body.zdr"
}
```

The slide, the barrel, the magazine and the sights stay those of the game, and hold on to the bones of your model. So:

- **Give it the bones of the weapon it comes from**, with the same names, in the same places. A part whose bone is missing has nothing to hold on to. A model without any bone is refused when the server starts, and the console says so.
- **Give it a name of its own**, one that no model of the game has.
- Its textures are in the file. It has one level of detail: keep it light.
- The original keeps its own body, even in the hands of the player next to you.
- Two weapons can share the same file, as long as they are held the same way: two pistols, or two rifles.

The game has room for a few dozen more models of weapons, for all the resources of the server together. When it is full, the weapon keeps the body of the original and the F8 console says why.

## Limits

The bars of the weapon wheel (damage, accuracy, range) stay those of the original: only the game itself hits harder.

256 weapons at most for the whole server. The rate of fire, and the shape of the slide, the barrel or the magazine, cannot be changed yet.

A player whose Macca is older than 0.8.5 joins without an error, and does not have these weapons: `GiveWeaponToPed` tells the F8 console.
