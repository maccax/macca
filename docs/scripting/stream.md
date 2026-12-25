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

**Objects and animations, for now.** A vehicle to drive, a weapon, a character or clothes of your own are not possible yet.

They are files of this game. A file made for the previous one (`.ydr`, `.ytd`, `.ycd`...) is refused: it has to be made again.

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
- A file with the name of a file of the game is refused. Replacing the files of the game comes later.
- The objects of a `.ztyp` are known a moment after the game has read it. In a resource started while players are already there, wait for `IsModelInCdimage('my_chest')`.
- A file changed while players are in the game: they see the new one the next time they join.
- One file: 256 MB at most. Everything together: 32 GB. Above 16 MB, a file is sent and the server says so when it starts: out of 162,000 models of the game, 18 weigh more. A heavy one
  appears late and takes its place in the memory of every player; its textures are usually what to make smaller.
- Nobody takes your files from a disk or from the network. A player you let in, who knows how to read the memory of their own game, can still pull out what it
  shows them: no game fully prevents that.
- Only put your own work there, or what its author allows you to share.
