name 'macca-world'
author 'Macca'
version '1.0.0'
description "Le monde commun : l'heure, la météo, la densité de population et la police, les mêmes pour tous les joueurs"

shared_scripts {
    'bootstrap/sh_main.lua',
}

client_scripts {
    'modules/**/cl_*.lua',
}

server_scripts {
    'bootstrap/sv_main.lua',
    'modules/**/sv_*.lua',
}
