//! La clé du serveur que l'envoi du code crée (`macca-content`, `data\keys\server.key`) est celle dont le réseau fait son
//! certificat : la même clé publique des deux côtés, celle que les joueurs épinglent.

use macca_network::{ClientEndpoint, ServerEndpoint, Identity, Settings};

#[test]
fn key_created_per_send_done_certificate() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("keys").join("server.key");
    let key = macca_content::server_key(&path).unwrap();
    assert!(key.created());
    let identity = Identity::read(&path).unwrap();
    assert_eq!(identity.public_key().bytes(), &key.public());
    assert_eq!(Identity::from_bytes(&key.pkcs8_der()).unwrap().public_key(), identity.public_key());
    // Un joueur qui épingle cette clé se connecte.
    let s = ServerEndpoint::listen("127.0.0.1:0".parse().unwrap(), &identity, Settings::default()).unwrap();
    let c = ClientEndpoint::connect(s.address(), identity.public_key().pinned(), Settings::default()).unwrap();
    assert_eq!(c.player(), 1);
}
