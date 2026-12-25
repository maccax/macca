//! Les objets du pare-feu de Windows. `IsPortAllowed` ne sert à rien ici : elle répond oui à tout dès qu'une application du Store a une règle large.

use std::ffi::OsStr;
use std::path::Path;

use windows::Win32::Foundation::{CloseHandle, VARIANT_FALSE, VARIANT_TRUE, WAIT_OBJECT_0};
use windows::Win32::NetworkManagement::WindowsFirewall::{
    INetFwPolicy2, INetFwRule, INetFwRule3, NET_FW_ACTION_ALLOW, NET_FW_PROFILE2_ALL, NET_FW_PROFILE2_DOMAIN, NET_FW_PROFILE2_PRIVATE, NET_FW_PROFILE2_PUBLIC, NET_FW_RULE_DIR_IN, NetFwPolicy2, NetFwRule,
};
use windows::Win32::System::Com::{CLSCTX_INPROC_SERVER, COINIT, COINIT_APARTMENTTHREADED, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx, CoUninitialize, IDispatch};
use windows::Win32::System::Ole::IEnumVARIANT;
use windows::Win32::System::Threading::{GetExitCodeProcess, WaitForSingleObject};
use windows::Win32::System::Variant::VARIANT;
use windows::Win32::UI::Shell::{SEE_MASK_FLAG_NO_UI, SEE_MASK_NOCLOSEPROCESS, SHELLEXECUTEINFOW, ShellExecuteExW};
use windows::Win32::UI::WindowsAndMessaging::SW_HIDE;
use windows::core::{BSTR, Error, HRESULT, HSTRING, IUnknown, Interface, PCWSTR, Result as Said, w};

use crate::{ANY, Entry, Firewall, PROTOCOLS, Refusal, holds, same};

const ACCESS_DENIED: HRESULT = HRESULT(0x8007_0005_u32 as i32);
/// « Non », ou la fenêtre fermée ; Windows la ferme lui-même si personne n'est là pour répondre.
const CANCELLED: HRESULT = HRESULT(0x8007_04C7_u32 as i32);
const TOO_LATE: HRESULT = HRESULT(0x8007_05B4_u32 as i32);
/// Une fois l'accord donné, poser une règle prend une seconde.
const PATIENCE_MS: u32 = 60_000;

impl From<Error> for Refusal {
    fn from(e: Error) -> Refusal {
        match e.code() {
            ACCESS_DENIED => Refusal::Administrator,
            CANCELLED => Refusal::Consent,
            code => Refusal::Windows(code.0),
        }
    }
}

pub fn words(code: i32) -> String {
    Error::from_hresult(HRESULT(code)).to_string()
}

/// COM ouvert sur ce fil, le temps de `then` : ses objets sont rendus avant qu'il se ferme.
fn with_com<T>(kind: COINIT, then: impl FnOnce() -> T) -> T {
    // SAFETY: ouvert et fermé sur ce fil, autant de fois l'un que l'autre ; un fil déjà ouvert autrement le reste.
    let opened = unsafe { CoInitializeEx(None, kind) }.is_ok();
    let done = then();
    if opened {
        // SAFETY: voir au-dessus.
        unsafe { CoUninitialize() };
    }
    done
}

fn with_policy<T>(then: impl FnOnce(&INetFwPolicy2) -> Result<T, Refusal>) -> Result<T, Refusal> {
    with_com(COINIT_MULTITHREADED, || {
        // SAFETY: un objet du pare-feu, créé sur le fil où COM est ouvert.
        let policy: INetFwPolicy2 = unsafe { CoCreateInstance(&NetFwPolicy2, None, CLSCTX_INPROC_SERVER) }?;
        then(&policy)
    })
}

/// `None` : elle ne parle pas de nous. Celle d'une application du Store ou d'un service ne vaut que pour eux.
fn entry(rule: &INetFwRule) -> Said<Option<Entry>> {
    // SAFETY: un objet du pare-feu, lu par ses méthodes.
    unsafe {
        let protocol = rule.Protocol()?;
        let ported = PROTOCOLS.iter().any(|(_, ours)| *ours == protocol);
        if !(ported || protocol == ANY) || rule.Direction()? != NET_FW_RULE_DIR_IN || !rule.Enabled()?.as_bool() {
            return Ok(None);
        }
        let package = rule.cast::<INetFwRule3>().and_then(|r| r.LocalAppPackageId()).unwrap_or_default();
        if !package.is_empty() || !rule.ServiceName().unwrap_or_default().is_empty() {
            return Ok(None);
        }
        let from = rule.RemoteAddresses()?.to_string();
        Ok(Some(Entry {
            allows: rule.Action()? == NET_FW_ACTION_ALLOW,
            protocol,
            ports: if ported { rule.LocalPorts()?.to_string() } else { String::new() },
            program: rule.ApplicationName()?.to_string(),
            networks: rule.Profiles()?,
            everyone: from.is_empty() || from == "*",
        }))
    }
}

/// Chaque règle d'entrée active qui peut nous concerner ; une qui ne se lit pas se saute.
fn entries(policy: &INetFwPolicy2) -> Said<Vec<(INetFwRule, Entry)>> {
    let mut found = Vec::new();
    // SAFETY: les règles, données une à une par Windows ; la place d'une seule, à nous.
    unsafe {
        let rules: IEnumVARIANT = policy.Rules()?._NewEnum()?.cast()?;
        loop {
            let (mut one, mut got) = ([VARIANT::default()], 0);
            // Interrompue, la liste ne vaut rien : un refus y manquerait peut-être.
            rules.Next(&mut one, &mut got).ok()?;
            if got == 0 {
                return Ok(found);
            }
            let rule = IDispatch::try_from(&one[0]).and_then(|r| r.cast::<INetFwRule>()).or_else(|_| IUnknown::try_from(&one[0]).and_then(|r| r.cast::<INetFwRule>()));
            if let Ok(rule) = rule
                && let Ok(Some(entry)) = entry(&rule)
            {
                found.push((rule, entry));
            }
        }
    }
}

fn firewall(policy: &INetFwPolicy2) -> Said<(Firewall, Vec<INetFwRule>)> {
    let (mut filtered, mut sealed) = (0, 0);
    // SAFETY: un objet du pare-feu, lu par ses méthodes.
    unsafe {
        let here = policy.CurrentProfileTypes()?;
        for network in [NET_FW_PROFILE2_DOMAIN, NET_FW_PROFILE2_PRIVATE, NET_FW_PROFILE2_PUBLIC].into_iter().filter(|n| here & n.0 != 0) {
            if policy.get_FirewallEnabled(network)?.as_bool() {
                filtered |= if policy.get_DefaultInboundAction(network)? == NET_FW_ACTION_ALLOW { 0 } else { network.0 };
                sealed |= if policy.get_BlockAllInboundTraffic(network)?.as_bool() { network.0 } else { 0 };
            }
        }
    }
    let (rules, entries) = if filtered | sealed == 0 { (Vec::new(), Vec::new()) } else { entries(policy)?.into_iter().unzip() };
    Ok((Firewall { entries, filtered, sealed }, rules))
}

pub fn read() -> Result<Firewall, Refusal> {
    with_policy(|policy| Ok(firewall(policy)?.0))
}

/// Le nom d'une de nos règles : elle se remplace d'une fois à l'autre.
fn name(protocol: &str, program: &Path, port: u16) -> BSTR {
    BSTR::from(format!("Macca Server - {protocol} in {port} : {}", program.display()))
}

pub fn open(program: &Path, port: u16) -> Result<(), Refusal> {
    with_policy(|policy| {
        let (firewall, all) = firewall(policy)?;
        // SAFETY: des objets du pare-feu, utilisés par leurs méthodes, sur le fil où COM est ouvert.
        unsafe {
            let rules = policy.Rules()?;
            // Ce qui marche déjà ne se touche pas.
            for (label, protocol) in PROTOCOLS.into_iter().filter(|(_, protocol)| !firewall.opens(program, *protocol, port)) {
                let name = name(label, program, port);
                for _ in 0..16 {
                    if rules.Item(&name).is_err() || rules.Remove(&name).is_err() {
                        break;
                    }
                }
                let rule: INetFwRule = CoCreateInstance(&NetFwRule, None, CLSCTX_INPROC_SERVER)?;
                rule.SetName(&name)?;
                rule.SetApplicationName(&BSTR::from(program.display().to_string()))?;
                rule.SetProtocol(protocol)?;
                rule.SetLocalPorts(&BSTR::from(port.to_string()))?;
                rule.SetDirection(NET_FW_RULE_DIR_IN)?;
                rule.SetAction(NET_FW_ACTION_ALLOW)?;
                rule.SetProfiles(NET_FW_PROFILE2_ALL.0)?;
                rule.SetEnabled(VARIANT_TRUE)?;
                rules.Add(&rule)?;
            }
            // « Annuler », dans la fenêtre où Windows demandait s'il fallait laisser entrer ce programme, a posé un refus : il l'emporterait. Un refus d'un autre port, ou de tous les programmes, n'est pas à nous.
            for (rule, _) in all.iter().zip(&firewall.entries).filter(|(_, e)| !e.allows && e.everyone && same(&e.program, program) && holds(&e.ports, port)) {
                rule.SetEnabled(VARIANT_FALSE)?;
            }
        }
        Ok(())
    })
}

/// Ce programme, avec ces arguments, une fois l'accord de l'administrateur donné ; rend son code de sortie.
pub fn run_as_administrator(arguments: &str) -> Result<i32, Refusal> {
    run(w!("runas"), std::env::current_exe().unwrap_or_default().as_os_str(), arguments)
}

fn run(verb: PCWSTR, program: &OsStr, arguments: &str) -> Result<i32, Refusal> {
    let (file, parameters) = (HSTRING::from(program), HSTRING::from(arguments));
    let mut info = SHELLEXECUTEINFOW {
        cbSize: size_of::<SHELLEXECUTEINFOW>() as u32,
        // Ses erreurs, on les dit nous-mêmes.
        fMask: SEE_MASK_NOCLOSEPROCESS | SEE_MASK_FLAG_NO_UI,
        lpVerb: verb,
        lpFile: PCWSTR(file.as_ptr()),
        lpParameters: PCWSTR(parameters.as_ptr()),
        nShow: SW_HIDE.0,
        ..Default::default()
    };
    // SAFETY: une structure remplie ici, ses textes vivants jusqu'à la fin de l'appel ; puis le programme que Windows vient de rendre, attendu, lu et fermé.
    with_com(COINIT_APARTMENTTHREADED, || unsafe {
        ShellExecuteExW(&mut info)?;
        let mut code = 0;
        let read = match WaitForSingleObject(info.hProcess, PATIENCE_MS) {
            WAIT_OBJECT_0 => GetExitCodeProcess(info.hProcess, &mut code),
            _ => Err(TOO_LATE.into()),
        };
        let _ = CloseHandle(info.hProcess);
        read?;
        Ok(code as i32)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Le même chemin que pour l'administrateur, sans la fenêtre de Windows : un code de sortie revient entier.
    #[test]
    fn the_answer_is_the_exit_code() {
        let ask = |code: i32| run(w!("open"), OsStr::new("cmd.exe"), &format!("/c exit {code}"));
        assert_eq!([ask(0), ask(3), ask(TOO_LATE.0)], [Ok(0), Ok(3), Ok(TOO_LATE.0)]);
        assert!(matches!(run(w!("open"), OsStr::new(r"C:\absent\macca.exe"), ""), Err(Refusal::Windows(_))));
        assert!(words(TOO_LATE.0).contains("0x800705B4"), "{}", words(TOO_LATE.0));
    }
}
