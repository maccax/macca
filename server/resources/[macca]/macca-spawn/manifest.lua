
name 'macca-spawn'
author 'Macca'
version '1.0.0'
description "L'apparition du joueur : un point du serveur, le sol chargé, le personnage voulu, puis playerSpawned"

shared_scripts {
    'bootstrap/sh_main.lua',
}

client_scripts {
    'modules/**/cl_*.lua',
}
