name 'macca-spawn'
author 'Macca'
version '1.0.0'
description "Spawns the player: a point of the server, the ground loaded, the chosen character, then playerSpawned"

shared_scripts {
    'bootstrap/sh_main.lua',
}

client_scripts {
    'modules/**/cl_*.lua',
}
