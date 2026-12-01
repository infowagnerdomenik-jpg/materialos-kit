// The title bar of this app: its buttons are set in config/title_bar.toml; here only their actions.
// (The catalog does nothing with them yet.)

import M3E

M3TitleBar {
    onTriggered: id => console.log("title bar:", id)
}
