//! Original DeepSea ring-shark vector mark (approved direction 02).

/// Render the circular ring-shark mark as an SVG document in the given fill colour.
pub fn ring_shark_svg(fill: &str) -> String {
    format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64" width="64" height="64">
<path fill="{fill}" fill-rule="evenodd" d="
M33.5 3.5
C47.5 3.5 59.5 14.5 61 28.5
C60 22.5 56 17.5 50.5 15.5
C53.5 20 53.5 26 50.5 30.5
C51.5 25 50 19.5 45 16.5
C39.5 13.5 32 14.5 27.5 18.5
C22.5 23 21.5 30.5 24.5 36
C28 42 35.5 44 41 41.5
C35.5 44.5 27.5 43.5 22.5 38
C17 32 16.5 22.5 21.5 16
C25 11.5 29 9 33 7.5
C25 9 17 14.5 13 22.5
C8 32 9.5 44.5 18 52.5
C26.5 60.5 40 61 49.5 54
C57 48 60.5 39 59.5 30
C61.5 41 56.5 53.5 45.5 59
C33 65 16 60.5 8 48.5
C0.5 37 2.5 22 12 12.5
C18 6.5 25.5 3.5 33.5 3.5 Z" />
<path fill="{fill}" d="
M44.5 8.5
C39.5 5.5 33 4.5 27 6.5
C31.5 7 35.5 9.5 38 13.5
C39 15.5 39.5 18 39 20.5
C41 17.5 43.5 14.5 47.5 12.5
C46 11 45 9.5 44.5 8.5 Z" />
<path fill="{fill}" d="
M47 21
C52 21.5 56.5 25.5 58 31
C54.5 29.5 51.5 30.5 49.5 33.5
L47.5 32.5
L46 36.5
L43.5 34.5
L41 37.5
L39.5 35
C41.5 30 42 25 40.5 21.5
Z" />
<path fill="{fill}" d="M46 20.5 C48 20.5 49.5 22 49.5 24 C49.5 26 48 27.5 46 27.5 C44 27.5 42.5 26 42.5 24 C42.5 22 44 20.5 46 20.5 Z" />
<path fill="{fill}" d="
M21 24.5
C18.5 29.5 18.5 35.5 21 40.5
C20.5 35 21.5 29.5 24 25.5 Z" />
<path fill="{fill}" d="
M25.5 26.5
C23.5 30.5 23.5 35 25 38.5
C25 34 25.5 30 27.5 27 Z" />
<path fill="{fill}" d="
M34 55.5
C40 55 45.5 52 49 47.5
C51 44.5 52 40.5 51.5 36.5
C54 40.5 54 46 51.5 50.5
C48 56 41.5 59 34.5 58.5 Z" />
</svg>"##
    )
}

/// Convert the SVG fill colour into the markup used by the app's `svg().data(...)` element.
pub fn ring_shark_data(fill_hex: u32) -> Vec<u8> {
    ring_shark_svg(&format!("#{fill_hex:06x}")).into_bytes()
}

/// Monochrome application icon used for window/dock/EXE resources (light on transparent).
pub fn app_icon_svg(light: bool) -> String {
    let fill = if light { "#e5eef8" } else { "#214e86" };
    ring_shark_svg(fill)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The README artwork is the same vector as the in-app mark, so the two
    /// cannot drift apart silently.
    #[test]
    fn readme_logo_matches_in_app_mark() {
        let committed = include_str!("../../../../doc/deepsea/gpui/logo-02.svg");
        assert_eq!(committed, ring_shark_svg("#214e86"));
    }
}
