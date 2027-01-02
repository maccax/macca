# Your own models, textures and animations

Put the files in a folder named `stream` in your resource. Nothing to declare in the manifest.

```
my-resource/
├── manifest.lua
├── client.lua
└── stream/
    ├── my_chest.zdr          a model
    ├── my_objects.ztyp       declares the objects: without it, CreateObject does not know them
    └── gestures/
        └── my_gestures.zcd   animations
```

Sub-folders are free: the game only knows a file by its last name, without its extension.

```lua
-- client.lua
CreateThread(function()
    local chest = CreateObject('my_chest', GetEntityCoords(PlayerPedId()) + vector3(0.0, 2.0, -1.0))

    RequestAnimDict('my_gestures')
    while not HasAnimDictLoaded('my_gestures') do Wait(0) end
    PlayEntityScriptedAnim(PlayerPedId(), { dict = 'my_gestures', clip = 'wave' })
end)
```

## What the game takes

| File | What it is |
|---|---|
| `.zdr` | a model, with its materials, its images, its collision and its skeleton |
| `.zdd` | several models in one file |
| `.zft` | a model that breaks |
| `.ztd` | textures |
| `.ztyp` | declares objects: their name, their size, how far they are seen |
| `.zcd` | animations |
| `.zbn` | floors and walls alone, that stop characters and cars, with nothing to see |
| `.zmap`, `.zmt` | a map, and the rooms of an [interior](added-interiors.md) |

**A vehicle, clothes, a weapon or an interior of your own** takes a list, or a few files, in the same folder: [vehicles](added-vehicles.md), [clothes](added-clothes.md), [weapons](added-weapons.md), [interiors](added-interiors.md). A character of your own is not possible yet.

They are files of this game. A file made for the previous one (`.ydr`, `.ytd`, `.ycd`...) is refused: it has to be made again.

Do you write these files with your own tool? A list of definitions (`.ztyp`, `.zmap`, `.zmt`) says how many of its 4 KB pages the game keeps once it is read: the 16-bit number at 0x4E of its first part. Write 0, to keep
them all. With too few, the game gives its end to another file in the middle of a session, and the rooms of an interior stop working after a minute. The server does not send such a file, and its console says why.

A model is 224 bytes long (0xE0), in a `.zdd` too, and each of its addresses is empty or leads somewhere in the file. The game follows them one by one as it loads the file, and closes on a wrong one: the server keeps such a `.zdd`, and says so.

## Put your objects in the world

A building, a ramp, two hundred palm trees: list what goes where, and the game places them itself, near or far, like the objects of its own map. No script runs, nothing goes through the network, and every player of your server has them.

```json
{
  "format": 1,
  "places": [
    { "model": "my_terrace", "at": [-2036.0, -5660.0, 1.95], "heading": 270 },
    { "model": "my_crate", "at": [-2034.2, -5656.6, 3.15], "turn": [0, 0, 0.6, 0.8], "far": 120 }
  ]
}
```

Save it as `stream/places.json`, next to the `.zdr` and the `.ztyp` of your objects. **An object of the game** goes there too, by its name: `prop_am_bin_33a`, a bin; `prop_am_door_com_05a_r`, a door that players push. Nothing of the game is sent.

- `at` is where the origin of the object goes, in metres. `heading` turns it, in degrees; `turn` is a whole rotation (x, y, z, w) when it also leans.
- `far` is from how far it is seen, in metres. Without it, the distance written in your `.ztyp`.
- Its floor, its walls and its stairs come with the model: players walk and drive on it.
- To keep one object under the control of a script (a door, a lift, something that disappears), create it with `CreateObject` instead.
- 65,536 objects at most for a server. They stay until the player leaves, even if the resource stops.
- A model the game does not know is left out, and the F8 console names it.

If your editor makes map files of this game (`.zmap`), put them in `stream/` as they are.

**A floor or walls without a model**: a `.zbn` in the coordinates of the world. The game loads it when a player comes near and lets it go when they leave. For a large place, make several, one per block: each loads on its own.

## Change what is already in the game

**A file with the name of a file of the game takes its place**, for the players of your server and only while they are there: a street bench, an animation, a texture of the interface. Nothing changes on their disk.

```
stream/
└── prop_am_bench_26a.zdr     every bench of this kind in the city is now yours
```

- It works for models (`.zdr`, `.zdd`, `.zft`), textures (`.ztd`) and animations (`.zcd`). Not for `.ztyp`: declare your objects under your own names.
- Your model brings its own images: it no longer finds those of the game.
- What the game is using when a player joins changes as soon as the game lets go of it. A few textures of the interface never are: after half a minute, the F8 console names the files that still wait.
- Two resources with the same file: the first one to start wins.

**To change a wall, a pavement or a sign without touching a model**, put your pictures in a `.ztd` under the names they have in the game, and name this file in a list:

```json
{
  "format": 1,
  "pictures": ["my_street.ztd"]
}
```

Save it as `stream/pictures.json`. Every building that uses one of these pictures then shows yours, everywhere in the city. A server can change 120 pictures at most.

## What happens

1. **On the server**, each file is checked when the resource starts. What the game could not read stays there, and the console says which file and why.
2. **On its way**, a file travels once, compressed, encrypted and signed by your server. A player keeps it from one visit to the next, encrypted, in the storage of your server
   (Settings > Storage in the launcher).
3. **The keys** leave your server when it lets the player in, after `playerConnecting`, and never touch their disk. Someone you turn away only holds scrambled bytes.
   One exception: the resource of your [loading screen](lua-api.md#loading-screen), which opens before.
4. **In the game**, the names are known before your first script runs. The bytes are only opened when the game needs them, in memory.

## Good to know

- Names: letters without accents, digits, `_` and `-`. Start them with something of your own (`my_`), so that two resources never use the same.
- Two resources with a file of the same name: the first one to start wins, and the console says so.
- The objects of a `.ztyp` are known a moment after the game has read it. In a resource started while players are already there, wait for `IsModelInCdimage('my_chest')`.
- A file changed while players are in the game: they see the new one the next time they join.
- One file: 256 MB at most. Everything together: 32 GB. A file heavier than the heaviest of the game is sent all the same, and the server says so
  when it starts, with its number and the game's: above 16 MB (out of 162,000 models of the game, 18 weigh more), above 277,474 triangles for a vehicle seen up close, or with an image wider than
  2048 pixels. A resource names its ten heaviest files, and counts the others. A heavy file appears late and takes its place in the memory of every player. `web_contentWarnPercent` moves these marks, or turns the warning off.
- Nobody takes your files from a disk or from the network. A player you let in, who knows how to read the memory of their own game, can still pull out what it
  shows them: no game fully prevents that.
- Only put your own work there, or what its author allows you to share.
