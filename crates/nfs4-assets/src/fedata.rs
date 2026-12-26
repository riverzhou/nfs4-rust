//! Per-car front-end blurb (`DATA/CARS/<ID>/CAR.VIV` member `fedata.<LANG>`).
//!
//! These files are the text behind the car-showcase page. The first part is a
//! small binary header; the readable text is a single run of NUL-terminated
//! strings. Their order was read from `DATA/CARS/LDIA/CAR.VIV:fedata.eng`:
//!
//! ```text
//!  0 manufacturer          8 width             16 tyres
//!  1 model                 9 height            17 top speed
//!  2 full name            10 engine            18 0-60
//!  3 price                11 displacement      19 0-100
//!  4 production           12 power             20 transmission
//!  5 weight               13 torque            21 gears
//!  6 weight distribution  14 redline           22 onward: history, paints
//!  7 length               15 brakes
//! ```
//!
//! The showcase reads indices 0..=21; the rest of the run is history lines and
//! paint names. Not every car has a spec sheet: the bonus/pursuit entries
//! (`B911`, `BCAM`, `PP91`, ...) only contain a name run shorter than the
//! stat table. Those are valid files with `has_specs == false`. The simple
//! wording is ours; the run order and the short-file shape are observed data.

use crate::AssetError;

/// Strings extracted from one `fedata.<LANG>` file.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Fedata {
    /// The long readable run was long enough to carry the 22-field spec table.
    pub has_specs: bool,
    pub manufacturer: String,
    pub model: String,
    pub full_name: String,
    pub price: String,
    pub production: String,
    pub weight: String,
    pub weight_distribution: String,
    pub length: String,
    pub width: String,
    pub height: String,
    pub engine: String,
    pub displacement: String,
    pub power: String,
    pub torque: String,
    pub redline: String,
    pub brakes: String,
    pub tyres: String,
    pub top_speed: String,
    pub zero_to_sixty: String,
    pub zero_to_hundred: String,
    pub transmission: String,
    pub gears: String,
    /// Remaining strings of the run (history lines, paint names).
    pub extra: Vec<String>,
}

/// The stat sheet is the first 22 strings (manufacturer .. gears); the
/// following strings are history and paint names.
const SPEC_STRING_COUNT: usize = 22;
const MAX_FEDATA_BYTES: usize = 1 << 20;

fn printable(part: &[u8]) -> bool {
    let trimmed = trim(part);
    !trimmed.is_empty()
        && trimmed
            .iter()
            .all(|&b| b >= 0x20 || matches!(b, b'\t' | b'\r' | b'\n'))
}

fn trim(part: &[u8]) -> &[u8] {
    let is_space = |b: &u8| matches!(*b, b'\t' | b'\r' | b'\n' | b' ');
    let start = part.iter().position(|b| !is_space(b)).unwrap_or(part.len());
    let end = part
        .iter()
        .rposition(|b| !is_space(b))
        .map_or(start, |i| i + 1);
    &part[start..end]
}

fn decode(part: &[u8]) -> String {
    // The shipped tables are single-byte Latin-1 text (La Niña uses 0xF1 in
    // TEXT.ENG too). Decoding byte-wise keeps every language readable without
    // a code-page dependency.
    trim(part).iter().map(|&b| b as char).collect()
}

/// Longest run of consecutive printable NUL-terminated entries.
fn longest_printable_run(bytes: &[u8]) -> Vec<String> {
    let mut best: Vec<String> = Vec::new();
    let mut current: Vec<String> = Vec::new();
    for part in bytes.split(|&b| b == 0) {
        if printable(part) {
            current.push(decode(part));
        } else {
            if current.len() > best.len() {
                best = std::mem::take(&mut current);
            } else {
                current.clear();
            }
        }
    }
    if current.len() > best.len() {
        best = current;
    }
    best
}

/// Parse one `fedata.<LANG>` file. Files too short to contain the name trio
/// are rejected; valid short name-only files return `has_specs == false`.
pub fn parse(bytes: &[u8]) -> Result<Fedata, AssetError> {
    if bytes.len() > MAX_FEDATA_BYTES {
        return Err(AssetError::BadValue("fedata too large"));
    }
    let strings = longest_printable_run(bytes);
    if strings.len() < 3 {
        return Err(AssetError::BadValue("fedata: no name run"));
    }
    let mut out = Fedata::default();
    if strings[2].eq_ignore_ascii_case("Electronic Arts") {
        // Name / paint-list only shape (ELNI, PELN): "La Niña", "La Niña",
        // "Electronic Arts", colours...  Index 2 is the publisher here, not a
        // full name, and there is no manufacturer/model pair to show.
        out.full_name = strings[0].clone();
    } else {
        out.manufacturer = strings[0].clone();
        out.model = strings[1].clone();
        out.full_name = strings[2].clone();
    }
    if strings.len() < SPEC_STRING_COUNT {
        out.extra = strings[3..].to_vec();
        return Ok(out);
    }
    out.has_specs = true;
    let at = |i: usize| strings.get(i).cloned().unwrap_or_default();
    out.price = at(3);
    out.production = at(4);
    out.weight = at(5);
    out.weight_distribution = at(6);
    out.length = at(7);
    out.width = at(8);
    out.height = at(9);
    out.engine = at(10);
    out.displacement = at(11);
    out.power = at(12);
    out.torque = at(13);
    out.redline = at(14);
    out.brakes = at(15);
    out.tyres = at(16);
    out.top_speed = at(17);
    out.zero_to_sixty = at(18);
    out.zero_to_hundred = at(19);
    out.transmission = at(20);
    out.gears = at(21);
    out.extra = strings[SPEC_STRING_COUNT..].to_vec();
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn table(entries: &[&str]) -> Vec<u8> {
        let mut b = vec![0x04, 0x00, 0x00, 0x00];
        for e in entries {
            b.extend_from_slice(e.as_bytes());
            b.push(0);
        }
        b
    }

    fn spec_entries() -> Vec<&'static str> {
        vec![
            "Lamborghini",
            "Diablo SV",
            "Lamborghini Diablo SV",
            "$239,900",
            "Production",
            "3373 lbs",
            "41% / 59%",
            "176.0 in.",
            "80.3 in.",
            "43.9 in.",
            "48 valve, V12",
            "5707 cc",
            "523 bhp @ 7100 rpm",
            "446 lb-ft @ 5500 rpm",
            "7300 rpm",
            "14.0 in. / 13.2 in.",
            "235/35ZR18 / 335/30ZR18",
            "199 mph",
            "3.8 sec",
            "8.0 sec",
            "Manual",
            "5 speed",
            "Lamborghini",
            "company founded - 1962",
            "Rosso Imola",
        ]
    }

    #[test]
    fn parses_the_longest_run_and_spec_fields() {
        let mut bytes = vec![0u8; 0x120];
        bytes.extend_from_slice(b"Ldia\0");
        bytes.extend_from_slice(&[0x01, 0x02, 0x03, 0x00]);
        bytes.extend_from_slice(&table(&spec_entries()));
        let f = parse(&bytes).expect("parse fedata");
        assert!(f.has_specs);
        assert_eq!(f.manufacturer, "Lamborghini");
        assert_eq!(f.model, "Diablo SV");
        assert_eq!(f.full_name, "Lamborghini Diablo SV");
        assert_eq!(f.power, "523 bhp @ 7100 rpm");
        assert_eq!(f.top_speed, "199 mph");
        assert_eq!(f.zero_to_sixty, "3.8 sec");
        assert_eq!(f.gears, "5 speed");
        assert_eq!(
            f.extra,
            ["Lamborghini", "company founded - 1962", "Rosso Imola"]
        );
    }

    #[test]
    fn name_only_car_is_valid_but_has_no_stats() {
        // Shape of B911/fedata.eng: three name strings, then binary.
        let mut bytes = vec![0u8; 32];
        bytes.extend_from_slice(&table(&["Porsche", "Bonus 911 Turbo", "Bonus Porsche"]));
        bytes.extend_from_slice(&[0x01, 0x02, 0x00]);
        let f = parse(&bytes).expect("parse name-only fedata");
        assert!(!f.has_specs);
        assert_eq!(f.full_name, "Bonus Porsche");
        assert!(f.price.is_empty());
        assert!(f.top_speed.is_empty());
        assert!(f.extra.is_empty());
    }

    #[test]
    fn short_colour_run_after_a_name_is_not_mistaken_for_a_price() {
        // Shape of BCAM/fedata.eng: names plus one paint string.
        let bytes = table(&[
            "Chevrolet",
            "Bonus Camaro",
            "Bonus Chevrolet Camaro",
            "Torch Red",
        ]);
        let f = parse(&bytes).expect("parse short fedata");
        assert!(!f.has_specs);
        assert_eq!(f.extra, ["Torch Red"]);
        assert!(f.price.is_empty());
    }

    #[test]
    fn latin1_text_is_preserved() {
        let mut bytes = vec![0u8, 0, 0, 0];
        bytes.extend_from_slice(b"EA\0La Ni\xf1a\0La Ni\xf1a\0");
        let f = parse(&bytes).expect("parse latin-1 fedata");
        assert_eq!(f.full_name, "La Niña");
        assert_eq!(f.manufacturer, "EA");
    }

    #[test]
    fn electronic_arts_paint_list_shape_is_not_misread_as_a_full_name() {
        fn entries(parts: &[&[u8]]) -> Vec<u8> {
            let mut b = vec![0u8, 0, 0, 0];
            for p in parts {
                b.extend_from_slice(p);
                b.push(0);
            }
            b
        }
        let mut nina = b"La Ni".to_vec();
        nina.push(0xF1);
        nina.extend_from_slice(b"a");
        // ELNI/fedata.eng run: name, name, publisher, then paint names.
        let elni = entries(&[
            &nina,
            &nina,
            b"Electronic Arts",
            b"Yellow",
            b"Red",
            b"Blue",
            b"White",
            b"Black",
        ]);
        let f = parse(&elni).expect("parse ELNI fedata");
        assert!(!f.has_specs);
        assert_eq!(f.full_name, "La Niña");
        assert!(f.manufacturer.is_empty());
        assert!(f.model.is_empty());
        assert!(f.extra.contains(&"Yellow".to_string()));
        // PELN/fedata.eng run has only the two-name + publisher trio.
        let mut pursuit = b"Pursuit La Ni".to_vec();
        pursuit.push(0xF1);
        pursuit.extend_from_slice(b"a");
        let peln = entries(&[&pursuit, &pursuit, b"Electronic Arts"]);
        let f = parse(&peln).expect("parse PELN fedata");
        assert_eq!(f.full_name, "Pursuit La Niña");
        assert!(f.manufacturer.is_empty());
        assert!(f.model.is_empty());
        assert!(f.extra.is_empty());
    }

    #[test]
    fn rejects_empty_or_oversized_files() {
        assert!(parse(&[]).is_err());
        assert!(parse(&[0u8; 16]).is_err());
        assert!(parse(&vec![b'a'; MAX_FEDATA_BYTES + 1]).is_err());
    }
}
