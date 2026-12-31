//! The official Open-EQMS logo, as every renderer shows it. The images are square copies,
//! scaled down, of the project's logo without a background (`OEQMS_logo.png`, transparent
//! inside the ring too); the drawing itself is unchanged.

/// Who holds the rights and under what terms; shown by the program (GPL-2.0, section 2c).
pub const COPYRIGHT: &str = "Open-EQMS, Copyright (C) 2022-2026 Dromation. Free software under GPL-2.0-only, without any warranty.";

/// For window icons and larger uses, 256 x 256.
pub const LOGO: &[u8] = include_bytes!("../assets/open-eqms-logo-256.png");

/// For headers, 64 x 64.
pub const LOGO_SMALL: &[u8] = include_bytes!("../assets/open-eqms-logo-64.png");

/// The logos of the owner's own tools (64 x 64, rounded corners transparent), shown before their
/// entry in the menu: Open PPAP, and Open FMEA (the crossed bars).
pub const TOOL_PPAP: &[u8] = include_bytes!("../assets/open-ppap-64.png");
pub const TOOL_FMEA: &[u8] = include_bytes!("../assets/open-fmea-64.png");

/// The logo of a tool of the menu, by its name, when it has one of its own.
pub fn tool_logo(name: &str) -> Option<&'static [u8]> {
    match name {
        "Open PPAP" => Some(TOOL_PPAP),
        "Open FMEA" => Some(TOOL_FMEA),
        _ => None,
    }
}

/// The small logo as an `src` a page can hold in itself, so it needs no second request.
pub fn logo_data_uri() -> String {
    format!("data:image/png;base64,{}", base64(LOGO_SMALL))
}

/// Standard base64 (RFC 4648) with padding.
pub fn base64(bytes: &[u8]) -> String {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut text = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let byte = |index: usize| u32::from(chunk.get(index).copied().unwrap_or(0));
        let bits = byte(0) << 16 | byte(1) << 8 | byte(2);
        for index in 0..4 {
            if index <= chunk.len() {
                text.push(char::from(
                    ALPHABET[(bits >> (18 - 6 * index)) as usize & 63],
                ));
            } else {
                text.push('=');
            }
        }
    }
    text
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_tools_have_their_own_logos() {
        for name in ["Open PPAP", "Open FMEA"] {
            let png = tool_logo(name).expect("a logo");
            assert_eq!(&png[1..4], b"PNG", "{name}");
        }
        assert_eq!(tool_logo("SHARK"), None);
    }

    #[test]
    fn the_logo_can_be_held_in_a_page() {
        assert_eq!(base64(b""), "");
        assert_eq!(base64(b"f"), "Zg==");
        assert_eq!(base64(b"fo"), "Zm8=");
        assert_eq!(base64(b"foobar"), "Zm9vYmFy");
        assert!(logo_data_uri().starts_with("data:image/png;base64,iVBORw0KGgo"));
    }
}
