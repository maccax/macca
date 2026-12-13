name 'macca-example-counter'
author 'Macca'
version '1.0.0'
description 'Exemple : une ressource qui offre des exports (un compteur partagé entre ressources)'

shared_scripts {
    'bootstrap/sh_main.lua',
}

client_scripts {
    'modules/**/cl_*.lua',
}
