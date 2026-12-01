//! Overlay: the layer of a window above its content, where pop-ups (menus) put themselves – and the content
//! below it, e.g. as the source of a blurred background. The window (part "window") registers both; a
//! pop-up finds them by its window. Nothing to decide here: the part only connects window and pop-ups, so
//! that they do not depend on each other.
