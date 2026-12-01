// Menu (Material 3 Expressive): a pop-up with groups of items, opened at an anchor. Measures, corners,
// colors and its place in the window come from Rust (mod.rs); it opens and closes on Google's springs
// (size: fast spatial, opacity: fast effects) and closes on a tap beside it, Escape and Back.
//
//   M3IconButton { id: more; icon: "more_vert"; text: qsTr("app.more"); onClicked: menu.open(more) }
//   M3Menu {
//       id: menu
//       blur: true                       // option: see-through, blurred background (never glass)
//       M3MenuGroup {
//           M3MenuItem { text: qsTr("app.copy"); icon: "content_copy"; trailingText: "Ctrl+C"; onClicked: … }
//           M3MenuItem { text: qsTr("app.paste"); icon: "content_paste" }
//       }
//       M3MenuGroup {
//           label: qsTr("app.sort")
//           M3MenuItem { text: qsTr("app.name"); selectable: true; selected: true }
//           M3MenuItem { text: qsTr("app.date"); selectable: true }
//       }
//   }
//
// An item closes the menu by itself (`keepOpen: true` prevents it). The menu takes no room where it is
// declared; when open it lies in the window's overlay.

import QtQuick
import QtQuick.Window

Item {
    id: menu

    enum Style { Standard, Vibrant }
    enum Position { Below, Above, Start, End }

    /// Colors: Standard (Google's default) or Vibrant (tertiary).
    property int style: M3Menu.Standard
    /// Option: the groups become see-through and show the background blurred. Not Google's default.
    property bool blur: false
    /// Where the menu goes relative to its anchor.
    property int position: M3Menu.Below
    /// Moves the menu from its place (x is mirrored for right-to-left languages).
    property point offset: Qt.point(0, 0)

    readonly property bool opened: popup.shown
    default property alias groups: column.data

    signal closed()

    readonly property var metrics: M3MenuBridge.metrics
    readonly property bool rtl: Qt.application.layoutDirection === Qt.RightToLeft

    property Item anchorItem: null
    property Item overlay: null
    property Item backdrop: null
    /// The role of the surface where the menu opens (what its groups lie on).
    property int underlay: -1

    /// Opens the menu at `anchor` (e.g. the button that opens it).
    function open(anchor: Item) {
        const window = anchor ? anchor.Window.window : null
        const overlay = window ? M3Overlay.overlay(window) : null
        if (!overlay)
            return
        menu.anchorItem = anchor
        menu.overlay = overlay
        menu.backdrop = M3Overlay.content(window)
        menu.underlay = M3SurfaceBridge.roleAt(anchor)
        popup.shown = true
        menu.place()
        popup.forceActiveFocus()
    }

    function close() {
        if (!popup.shown)
            return
        popup.shown = false
        menu.closed()
    }

    function toggle(anchor: Item) {
        if (popup.shown)
            menu.close()
        else
            menu.open(anchor)
    }

    function place() {
        if (!menu.overlay || !menu.anchorItem)
            return
        const a = menu.anchorItem.mapToItem(menu.overlay, 0, 0, menu.anchorItem.width, menu.anchorItem.height)
        const p = M3MenuBridge.place(a, popup.width, popup.height, menu.overlay.width, menu.overlay.height,
                                     menu.position, menu.offset.x, menu.offset.y, menu.rtl)
        popup.x = p.x
        popup.y = p.y
        popup.originX = p.originX
        popup.originY = p.originY
    }

    /// All items that can take the keyboard focus, in order.
    function focusableItems(): list<Item> {
        const out = []
        for (const group of column.children) {
            if (!(group instanceof M3MenuGroup) || !group.visible)
                continue
            for (const item of (group as M3MenuGroup).entries)
                if (item instanceof M3MenuItem && item.visible && item.enabled)
                    out.push(item)
        }
        return out
    }

    function moveFocus(step: int) {
        const items = menu.focusableItems()
        if (items.length === 0)
            return
        let i = items.findIndex(item => (item as M3MenuItem).focused)
        i = i < 0 ? (step > 0 ? 0 : items.length - 1) : (i + step + items.length) % items.length
        ;(items[i] as M3MenuItem).takeFocus()
    }

    width: 0
    height: 0

    // a tap beside the menu closes it
    MouseArea {
        parent: menu.overlay ? menu.overlay : menu
        anchors.fill: parent
        visible: popup.shown
        onPressed: menu.close()
    }

    FocusScope {
        id: popup

        property bool shown: false
        property real originX: 0
        property real originY: 0

        parent: menu.overlay ? menu.overlay : menu
        // shown while open and while it fades out; takes no input once it is closing
        visible: popup.shown || fade.value > 0.001
        enabled: popup.shown
        width: column.width
        height: Math.min(column.height, menu.overlay ? menu.overlay.height - 2 * menu.metrics.windowMarginY : column.height)
        opacity: fade.value

        onWidthChanged: if (popup.shown) menu.place()
        onHeightChanged: if (popup.shown) menu.place()

        transform: Scale {
            origin.x: popup.originX * popup.width
            origin.y: popup.originY * popup.height
            xScale: opening.value
            yScale: opening.value
        }

        M3Spring {
            id: opening
            target: popup.shown ? 1 : menu.metrics.closedScale
            speed: M3Motion.Fast
            kind: M3Motion.Spatial
            threshold: 0.001
        }

        M3Spring {
            id: fade
            target: popup.shown ? 1 : 0
            speed: M3Motion.Fast
            kind: M3Motion.Effects
            threshold: 0.001
        }

        Keys.onEscapePressed: menu.close()
        Keys.onBackPressed: menu.close()
        Keys.onDownPressed: menu.moveFocus(1)
        Keys.onUpPressed: menu.moveFocus(-1)

        Flickable {
            anchors.fill: parent
            contentWidth: column.width
            contentHeight: column.height
            interactive: contentHeight > height
            clip: interactive
            boundsBehavior: Flickable.StopAtBounds

            Column {
                id: column
                spacing: menu.metrics.groupGap
                // the groups take their colors and background from this menu
                onChildrenChanged: {
                    for (const child of column.children)
                        if (child instanceof M3MenuGroup)
                            (child as M3MenuGroup).menu = menu
                }
                width: {
                    let w = 0
                    for (const child of column.children)
                        w = Math.max(w, child.implicitWidth)
                    return w
                }
            }
        }
    }
}
