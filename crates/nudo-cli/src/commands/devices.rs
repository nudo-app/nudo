//! `nudo device add|ls|revoke`: the devices with access to the server (ADR 0048). A device
//! is a session of the server, which a pairing code created; `add` creates a code, `ls`
//! lists the devices that are not revoked and `revoke` cuts one off.

use chrono::{DateTime, Local, Utc};
use nudo_core::api::{
    API_VERSION_DEVICES, API_VERSION_USERS, Device, PairLink, normalize_pairing_code,
};
use nudo_core::model::SHORT_ID_LEN;
use nudo_core::text::escape_line;
use serde::Serialize;
use uuid::Uuid;

use super::Ctx;
use crate::cli::{DeviceAction, DeviceArgs};
use crate::client_settings::is_loopback;
use crate::error::{Error, Result};
use crate::output::table::{Cell, Table};
use crate::output::{JsonOutput, Style};
use crate::qr;

/// `nudo device add`: a code that pairs a new device, and the link that carries it.
#[derive(Serialize)]
pub(crate) struct PairingOutput {
    pub(crate) device_name: String,
    /// As people read it, `ABCD-EFGH`.
    pub(crate) code: String,
    pub(crate) expires_at: DateTime<Utc>,
    /// `nudo://pair?server=…&code=…`, what the QR code holds.
    pub(crate) link: String,
}

impl JsonOutput for PairingOutput {}

/// `nudo device revoke`: the device that was cut off. A revoke answers with nothing, so
/// what is known of the device comes from the list read just before: nothing for one that
/// was not in it, such as a device that was revoked already.
#[derive(Serialize)]
pub(crate) struct DeviceRevoked {
    /// The device as the user named it.
    pub(crate) revoked: String,
    pub(crate) id: Option<Uuid>,
    pub(crate) device_name: Option<String>,
    /// It was the device that made the request.
    pub(crate) current: bool,
}

impl JsonOutput for DeviceRevoked {}

impl Ctx<'_> {
    pub(crate) fn device(&self, args: &DeviceArgs) -> Result<()> {
        self.client.require_api_version(API_VERSION_DEVICES)?;
        match &args.action {
            DeviceAction::Add { name } => self.device_add(name),
            DeviceAction::Ls => self.device_ls(),
            DeviceAction::Revoke { device } => self.device_revoke(device),
        }
    }

    fn device_add(&self, name: &str) -> Result<()> {
        let pairing = self.client.create_pairing(name)?;
        let server = self.client.server();
        let link = PairLink::new(server, &pairing.code).to_uri();
        let out = PairingOutput {
            device_name: name.trim().to_string(),
            code: pairing.code,
            expires_at: pairing.expires_at,
            link,
        };
        self.emit(&out, || pairing_text(&out, server, &self.style))
    }

    fn device_ls(&self) -> Result<()> {
        let devices = self.client.devices()?;
        // With more than one user on the server, say whose sessions these are.
        let owner = self.session_owner();
        self.emit(&devices, || {
            let list = device_list(&devices, &self.style);
            match &owner {
                Some(name) => format!(
                    "{}\n{list}",
                    self.style.dim(&fl!(
                        "cli-devices-of",
                        name = escape_line(name).into_owned()
                    ))
                ),
                None => list,
            }
        })
    }

    /// The name of the user of this client's session, when the server has several users.
    /// `None` on a server with one, which is how it has always been, and on one that does not
    /// know users.
    fn session_owner(&self) -> Option<String> {
        self.client.require_api_version(API_VERSION_USERS).ok()?;
        (self.client.users().ok()?.len() > 1)
            .then(|| self.client.me().ok().map(|me| me.name))
            .flatten()
    }

    fn device_revoke(&self, reference: &str) -> Result<()> {
        let devices = self.client.devices()?;
        let found = pick(&devices, reference, &self.style)?;
        // The ID of a device found is sent whole: what a person typed may be a name.
        let sent = found.map_or_else(|| reference.to_string(), |d| d.id.to_string());
        self.client
            .revoke_device(&sent)
            .map_err(|err| device_error(err, reference))?;
        let revoked = DeviceRevoked {
            revoked: reference.to_string(),
            id: found.map(|d| d.id),
            device_name: found.map(|d| d.device_name.clone()),
            current: found.is_some_and(|d| d.current),
        };
        self.emit(&revoked, || device_revoked(&revoked, &self.style))
    }
}

/// `nudo device add`: the code, the line to run on the new device and the QR code of the
/// link, or why there is none: a server on loopback cannot be reached from another device.
fn pairing_text(pairing: &PairingOutput, server: &str, style: &Style) -> String {
    let headline = fl!(
        "cli-pairing-code",
        name = escape_line(&pairing.device_name).into_owned(),
        when = when(pairing.expires_at)
    );
    code_text(headline, &pairing.code, &pairing.link, server, style)
}

/// What `nudo device add` and `nudo user invite` print about a code: `headline`, the code,
/// the line to run on the new device and the QR code of `link`, or why there is none.
pub(super) fn code_text(
    headline: String,
    code: &str,
    link: &str,
    server: &str,
    style: &Style,
) -> String {
    let mut out = headline;
    out.push_str(&format!("\n\n    {}\n\n", style.bold(code)));
    out.push_str(&fl!("cli-pairing-login"));
    let code = normalize_pairing_code(code);
    out.push_str(&format!("\n\n    nudo login {server} {code}\n\n"));
    if is_loopback(server) {
        out.push_str(&fl!("cli-pairing-loopback", server = server));
    } else if let Some(qr) = qr::render(link) {
        out.push_str(&fl!("cli-pairing-scan"));
        out.push_str("\n\n");
        out.push_str(qr.trim_end());
    } else {
        // A link too long for a QR code still pairs by hand.
        out.pop();
        out.pop();
    }
    out
}

/// The device that `reference` names among `devices`, if it names one of them. An exact
/// name comes first: a name such as `beef` could also be a fragment of an ID. Otherwise it
/// is an ID or a fragment of one, which names no device here if it is of one that was
/// revoked already: the server is asked about that.
///
/// A name or a fragment that fits several devices is refused, listing them.
fn pick<'a>(devices: &'a [Device], reference: &str, style: &Style) -> Result<Option<&'a Device>> {
    let named: Vec<&Device> = devices
        .iter()
        .filter(|d| d.device_name == reference)
        .collect();
    let candidates = if named.is_empty() {
        let fragment = reference.trim().to_lowercase();
        devices
            .iter()
            .filter(|d| {
                let id = d.id.to_string();
                fragment.len() >= nudo_core::model::MIN_ID_FRAGMENT_LEN
                    && (id.starts_with(&fragment) || id.ends_with(&fragment))
            })
            .collect()
    } else {
        named
    };
    match candidates.as_slice() {
        [] => Ok(None),
        [one] => Ok(Some(one)),
        several => {
            let lines = device_table(several, style);
            let refused = Error::Refused {
                code: "ambiguous",
                message: fl!(
                    "cli-device-ambiguous",
                    name = escape_line(reference).into_owned()
                ),
            };
            Err(refused.with_hint(fl!(
                "cli-hint-device-choose",
                devices = lines.replace('\n', "\n  ")
            )))
        }
    }
}

/// `err`, from naming a device by `reference`, in words about devices: the server's
/// `ambiguous` text of a server that predates `entity` speaks of tasks, as it does for every
/// ID fragment (one that reports the entity says it right), and what it calls an invalid ID
/// is a name that no active device has.
fn device_error(err: Error, reference: &str) -> Error {
    match err.code() {
        "ambiguous" if err.subject().is_none() => Error::Refused {
            code: "ambiguous",
            message: fl!(
                "error-ambiguous-device",
                prefix = reference.trim().to_lowercase()
            ),
        },
        "invalid" => Error::Refused {
            code: "not_found",
            message: fl!(
                "error-no-such-device",
                device = escape_line(reference).into_owned()
            ),
        },
        _ => err,
    }
}

/// `nudo device ls`: one line per device, or a note that there are none.
fn device_list(devices: &[Device], style: &Style) -> String {
    if devices.is_empty() {
        return style.dim(&fl!("cli-no-devices"));
    }
    let refs: Vec<&Device> = devices.iter().collect();
    device_table(&refs, style)
}

/// A device per line, lined up: the end of its ID, which `revoke` takes, its name, when it
/// was created and last used, and a mark if it is the current one. In colour, the current
/// device is highlighted and a device that was never used is dimmed.
fn device_table(devices: &[&Device], style: &Style) -> String {
    let mut table = Table::new(2);
    for device in devices {
        let id = device.id.to_string();
        let short = &id[id.len() - SHORT_ID_LEN..];
        let name = escape_line(&device.device_name);
        let created = fl!("cli-device-created", when = when(device.created_at));
        let (mut used, mut used_painted) = match device.last_used_at {
            Some(at) => {
                let text = fl!("cli-device-last-used", when = when(at));
                (text.clone(), text)
            }
            None => {
                let text = fl!("cli-device-never-used");
                let painted = style.dim(&text);
                (text, painted)
            }
        };
        if device.current {
            let mark = fl!("cli-device-current");
            used.push_str(&format!("  {mark}"));
            used_painted.push_str(&format!("  {}", style.accent(&style.bold(&mark))));
        }
        let name_painted = if device.current {
            style.accent(&name)
        } else {
            name.to_string()
        };
        table.row([
            Cell::painted(short, style.dim(short)),
            Cell::painted(&name, name_painted),
            Cell::new(&created),
            Cell::painted(&used, used_painted),
        ]);
    }
    table.render()
}

pub(super) fn when(at: DateTime<Utc>) -> String {
    at.with_timezone(&Local)
        .format("%Y-%m-%d %H:%M")
        .to_string()
}

/// `nudo device revoke`: what was cut off, and how to get back if it was this device.
fn device_revoked(revoked: &DeviceRevoked, style: &Style) -> String {
    let mut out = match (&revoked.device_name, revoked.id) {
        (Some(name), Some(id)) => {
            let id = id.to_string();
            fl!(
                "cli-device-revoked",
                name = escape_line(name).into_owned(),
                id = style.dim(&id[id.len() - SHORT_ID_LEN..])
            )
        }
        _ => fl!(
            "cli-device-revoked-as-named",
            id = escape_line(&revoked.revoked).into_owned()
        ),
    };
    if revoked.current {
        out.push('\n');
        out.push_str(&style.bold(&fl!("cli-device-revoked-current")));
    }
    out
}

#[cfg(test)]
mod tests {
    use chrono::TimeZone;

    use super::*;

    fn device(name: &str, id: &str, current: bool) -> Device {
        Device {
            id: id.parse().unwrap(),
            device_name: name.into(),
            created_at: Utc.with_ymd_and_hms(2026, 11, 1, 12, 0, 0).unwrap(),
            last_used_at: None,
            current,
        }
    }

    const A: &str = "01a1e898-3626-700d-80ee-7be2db4a1c81";
    const B: &str = "01a1e898-3627-7a00-9f11-0123456789ab";
    const C: &str = "01a1e899-0000-7a00-9f11-ffffffffbeef";

    fn devices() -> Vec<Device> {
        vec![
            device("laptop", A, true),
            device("phone", B, false),
            device("phone", C, false),
        ]
    }

    fn pairing(server: &str) -> PairingOutput {
        PairingOutput {
            device_name: "phone".into(),
            code: "ABCD-EFGH".into(),
            expires_at: Utc.with_ymd_and_hms(2026, 11, 1, 12, 0, 0).unwrap(),
            link: PairLink::new(server, "ABCD-EFGH").to_uri(),
        }
    }

    #[test]
    fn a_reachable_server_gets_the_login_line_and_a_qr_code() {
        let server = "https://nudo.example/nudo";
        let text = pairing_text(&pairing(server), server, &Style::plain());
        assert!(
            text.starts_with("Pairing code for phone, valid once until 2026-"),
            "{text}"
        );
        assert!(text.contains("\n\n    ABCD-EFGH\n\n"), "{text}");
        assert!(
            text.contains("\n\n    nudo login https://nudo.example/nudo ABCDEFGH\n\n"),
            "{text}"
        );
        let qr = qr::render(&pairing(server).link).unwrap();
        assert!(
            text.ends_with(&format!("app:\n\n{}", qr.trim_end())),
            "{text}"
        );
        assert!(!text.contains("cannot reach"), "{text}");
    }

    #[test]
    fn a_loopback_server_gets_a_warning_instead_of_a_qr_code() {
        let server = "http://127.0.0.1:7878";
        let text = pairing_text(&pairing(server), server, &Style::plain());
        assert!(
            text.contains("http://127.0.0.1:7878, which no other device can reach"),
            "{text}"
        );
        assert!(!text.contains(['█', '▀', '▄']), "{text}");
        assert!(!text.ends_with('\n'), "{text:?}");
    }

    #[test]
    fn a_link_too_long_for_a_qr_code_still_pairs_by_hand() {
        let server = format!("https://nudo.example/{}", "a".repeat(3000));
        let text = pairing_text(&pairing(&server), &server, &Style::plain());
        assert!(text.contains("nudo login https://nudo.example/"), "{text}");
        assert!(!text.contains("QR"), "{text}");
        assert!(!text.ends_with('\n'), "{text:?}");
    }

    #[test]
    fn a_name_is_looked_for_before_an_id() {
        let devices = devices();
        let style = Style::plain();
        let found = pick(&devices, "laptop", &style).unwrap().unwrap();
        assert_eq!(found.id, Uuid::parse_str(A).unwrap());
        // A name that is also a fragment of an ID is the name.
        let mut devices = devices;
        devices[0].device_name = "beef".into();
        let found = pick(&devices, "beef", &style).unwrap().unwrap();
        assert_eq!(found.id, Uuid::parse_str(A).unwrap());
    }

    #[test]
    fn an_id_or_a_fragment_of_it_names_a_device() {
        let devices = devices();
        let style = Style::plain();
        for reference in [A, "4A1C81", "01a1e898-3626"] {
            let found = pick(&devices, reference, &style).unwrap().unwrap();
            assert_eq!(found.id, Uuid::parse_str(A).unwrap(), "{reference}");
        }
        assert!(pick(&devices, "ffff", &style).unwrap().is_none());
        assert!(pick(&devices, "ab", &style).unwrap().is_none());
    }

    #[test]
    fn what_fits_several_devices_is_refused_with_the_candidates() {
        let devices = devices();
        let style = Style::plain();
        for reference in ["phone", "01a1e8"] {
            let err = pick(&devices, reference, &style).unwrap_err();
            assert_eq!(err.code(), "ambiguous", "{reference}");
            assert!(err.to_string().contains(reference), "{err}");
            let hint = err.hint().unwrap();
            assert!(hint.contains("6789ab"), "{hint}");
            assert!(hint.contains("phone") || hint.contains("laptop"), "{hint}");
        }
    }

    #[test]
    fn the_list_shows_each_device_once_with_the_current_marked() {
        let style = Style::plain();
        assert_eq!(device_list(&[], &style), "No active devices.");
        let mut devices = devices();
        devices[1].last_used_at = Some(Utc.with_ymd_and_hms(2026, 11, 2, 12, 0, 0).unwrap());
        let list = device_list(&devices, &style);
        let lines: Vec<&str> = list.lines().collect();
        assert_eq!(lines.len(), 3);
        assert!(
            lines[0].starts_with("4a1c81  laptop  created 2026-11-01"),
            "{list}"
        );
        assert!(lines[0].contains("never used"), "{list}");
        assert!(lines[0].ends_with("this device"), "{list}");
        assert!(lines[1].contains("last used 2026-11-02"), "{list}");
        assert!(!lines[1].contains("this device"), "{list}");
    }

    #[test]
    fn device_names_are_escaped() {
        let devices = [device("evil\u{1b}[2J", A, false)];
        let list = device_list(&devices, &Style::plain());
        assert!(!list.contains('\u{1b}'), "{list:?}");
    }

    #[test]
    fn revoking_the_current_device_says_how_to_get_back() {
        let style = Style::plain();
        let revoked = |current| DeviceRevoked {
            revoked: "laptop".into(),
            id: Some(Uuid::parse_str(A).unwrap()),
            device_name: Some("laptop".into()),
            current,
        };
        assert_eq!(
            device_revoked(&revoked(false), &style),
            "Revoked device laptop (4a1c81)"
        );
        let current = device_revoked(&revoked(true), &style);
        assert!(current.contains("nudod device add"), "{current}");
        let unlisted = DeviceRevoked {
            revoked: "beef".into(),
            id: None,
            device_name: None,
            current: false,
        };
        assert_eq!(device_revoked(&unlisted, &style), "Revoked device beef");
    }

    #[test]
    fn an_ambiguous_fragment_is_named_a_device_prefix() {
        let api = |code: &str| Error::Api {
            code: code.into(),
            message: "prefix 'ab' matches more than one task".into(),
            subject: None,
            reason: None,
        };
        let err = device_error(api("ambiguous"), " AB ");
        assert_eq!(err.code(), "ambiguous");
        assert_eq!(err.to_string(), "prefix 'ab' matches more than one device");
        let other = device_error(api("not_found"), "ab");
        assert_eq!(other.code(), "not_found");
        assert!(other.to_string().contains("more than one task"));
        let typo = device_error(api("invalid"), "nobody");
        assert_eq!(typo.code(), "not_found");
        assert_eq!(
            typo.to_string(),
            "no active device is named or has the ID 'nobody'"
        );
    }

    #[test]
    fn a_server_that_names_the_entity_is_not_reworded() {
        let api = Error::Api {
            code: "ambiguous".into(),
            message: "prefix 'ab' matches more than one comment".into(),
            subject: Some(crate::error::Subject {
                entity: "comment".into(),
                reference: "ab".into(),
            }),
            reason: None,
        };
        let err = device_error(api, "AB");
        assert!(matches!(err, Error::Api { .. }), "{err:?}");
    }
}
