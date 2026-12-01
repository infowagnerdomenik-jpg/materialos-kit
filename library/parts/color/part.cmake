# Color: the app's color roles (Material 3 dynamic color, Tonal Spot); the user may change the colors.
if(UNIX AND NOT APPLE AND NOT ANDROID)
    set(m3e_color_qt Gui DBus)   # the desktop portal (accent color)
else()
    set(m3e_color_qt Gui)
endif()
m3e_part(color
    SOURCES color.h
    QT ${m3e_color_qt}
)
