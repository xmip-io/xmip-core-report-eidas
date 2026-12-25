#![forbid(unsafe_code)]
//! `eIDAS`, Regulation (EU) No 910/2014 on electronic identification and
//! trust services, as amended by Regulation (EU) 2024/1183, in force since
//! 2024-05-20, with the implementing acts of 2025-09-29 on qualified time
//! stamps, validation and registered delivery (ADR-0072, amendment
//! 2026-12-09).
//!
//! What an integration platform sends and receives may carry an electronic
//! signature or seal: an AS2 Message an S/MIME signature and a signed
//! receipt (RFC 4130), an AS4 Message a signature too. An advanced
//! electronic seal is uniquely linked to its creator, identifies it, is
//! created with data under its control, and shows any later change of the
//! data (Article 36); a qualified one, made with a qualified certificate on
//! a qualified seal creation device, is presumed to keep the data intact
//! and its origin correct (Article 35(2), Article 38). Validation (Articles
//! 32, 32a and 40), qualified electronic time stamps (Articles 41 and 42)
//! and qualified electronic registered delivery (Articles 43 and 44) are a
//! qualified trust service provider's. Peppol's AS4 profile admits only
//! certificates `OpenPeppol` issues, so a Peppol signature is no qualified
//! seal.
//!
//! The regulation lays its duties on trust service providers and gives
//! effects to what an organization seals; what the Quest probes is what an
//! installation declares of its seals, which no transport declares today.

use report::{Action, Behind, Finding, Installation, Regulation, Requirement};
use report_safeguard::Duty;
use xcore::settings::Applies;

/// `eIDAS`.
#[derive(Clone, Copy, Debug)]
pub struct Eidas;

const REQUIREMENTS: &[&dyn Requirement] = &[
    &Declared {
        name: "Advanced seals on what is sent",
        citation: "Articles 35(1) and 36",
        side: Applies::Send,
        says: "Whether a Send Location's technology signs or seals what it sends, and with a \
               key under the organization's sole control, a node's configuration does not say, \
               and Xmip never reads it from an address or a name.",
        action: "Record, for each Send Location, whether its technology signs or seals what it \
                 sends, and with which key, from that technology's own configuration.",
    },
    &Declared {
        name: "Signatures and seals validated on receipt",
        citation: "Articles 32, 32a and 40",
        side: Applies::Receive,
        says: "Whether a Receive Location's technology validates the signature or seal on what \
               it receives, and against which certificates, a node's configuration does not \
               say, and Xmip never reads it from an address or a name.",
        action: "Record, for each Receive Location, whether its technology validates the \
                 signature or seal on what it receives, and against which certificates, from \
                 that technology's own configuration.",
    },
    &Duty {
        name: "Qualified seals",
        citation: "Articles 35(2) and 38",
        says: "A qualified electronic seal needs a qualified certificate for electronic seals \
               from a qualified trust service provider and a qualified seal creation device. \
               Xmip holds neither, and a Peppol signature, under a certificate OpenPeppol \
               issued, is no qualified seal.",
        action: "Where a qualified seal is asked, seal with a qualified certificate on a \
                 qualified seal creation device, at the Location's far end or before Xmip \
                 sends.",
    },
    &Duty {
        name: "Qualified time stamps",
        citation: "Articles 41(2) and 42",
        says: "Xmip dates what it records by the clock of the machine its program runs on \
               (ADR-0062), which is no qualified electronic time stamp: one is a qualified \
               trust service provider's.",
        action: "Where the date and time of a Message must be presumed accurate, have a \
                 qualified trust service provider time-stamp it.",
    },
    &Duty {
        name: "Qualified registered delivery",
        citation: "Articles 43(2) and 44",
        says: "A receipt the far end signs, as AS2's signed receipt (RFC 4130), shows what it \
               received; a qualified electronic registered delivery service, whose data is \
               presumed intact and its sending and receipt dated, is a qualified trust service \
               provider's.",
        action: "Where qualified electronic registered delivery is asked, send through a \
                 service a qualified trust service provider runs.",
    },
];

impl Regulation for Eidas {
    fn name(&self) -> &'static str {
        "eIDAS"
    }

    fn title(&self) -> &'static str {
        "Regulation (EU) No 910/2014 on electronic identification and trust services, eIDAS, as \
         amended by Regulation (EU) 2024/1183"
    }

    fn requirements(&self) -> &[&dyn Requirement] {
        REQUIREMENTS
    }
}

/// What each Location on one side declares of signing, sealing or
/// validating: a node's configuration says nothing of it (open problem
/// 462), so a gap per Location, and not applicable without one.
struct Declared {
    name: &'static str,
    citation: &'static str,
    side: Applies,
    says: &'static str,
    action: &'static str,
}

impl Requirement for Declared {
    fn name(&self) -> &'static str {
        self.name
    }

    fn citation(&self) -> &'static str {
        self.citation
    }

    fn probe<'a>(&'a self, installation: &'a dyn Installation) -> Finding<'a> {
        let bound = match report::quest::bound(installation.configuration()) {
            Ok(bound) => bound,
            Err(reason) => return Finding::unbound(reason),
        };
        let behind = Behind::located(
            report::quest::locations(installation.configuration(), &bound)
                .into_iter()
                .filter(|(side, _)| *side == self.side),
        );
        if behind.is_empty() {
            let none = if self.side == Applies::Send {
                "The node has no Send Location."
            } else {
                "The node has no Receive Location."
            };
            return Finding::not_applicable(none, behind);
        }
        Finding::gap(self.says, behind, vec![Action::outside(self.action)])
    }
}

#[cfg(test)]
mod tests;
