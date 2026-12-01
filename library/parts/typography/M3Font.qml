// Font Google Sans Flex and Google's 15 type roles (with emphasized styles); measures from Rust (mod.rs).
//
//   Text { font: M3Font.font(M3Font.BodyLarge); lineHeight: M3Font.lineHeight(M3Font.BodyLarge)
//          lineHeightMode: Text.FixedHeight }
//   Text { font: M3Font.emphasized(M3Font.LabelLarge) }

pragma Singleton

import QtQuick

QtObject {
    enum Role {
        DisplayLarge, DisplayMedium, DisplaySmall,
        HeadlineLarge, HeadlineMedium, HeadlineSmall,
        TitleLarge, TitleMedium, TitleSmall,
        BodyLarge, BodyMedium, BodySmall,
        LabelLarge, LabelMedium, LabelSmall
    }

    readonly property string family: loader.name
    readonly property bool ready: loader.status === FontLoader.Ready

    readonly property FontLoader loader: FontLoader {
        source: Qt.resolvedUrl("GoogleSansFlex.ttf")
    }

    /// The font of a role.
    function font(role: int): font {
        return make(M3TypographyBridge.style(role, false))
    }

    /// The emphasized style of a role (Google: same measures, heavier).
    function emphasized(role: int): font {
        return make(M3TypographyBridge.style(role, true))
    }

    function make(s: var): font {
        return Qt.font({ family: family, pixelSize: s.size, weight: s.weight, letterSpacing: s.tracking })
    }

    /// Line height of a role in px (use with `lineHeightMode: Text.FixedHeight`).
    function lineHeight(role: int): real {
        return M3TypographyBridge.style(role, false).lineHeight
    }
}
