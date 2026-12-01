# Motion: the springs of the app's motion scheme (Material 3 Expressive) and the system's animation speed.
if(UNIX AND NOT APPLE AND NOT ANDROID)
    set(m3e_motion_qt Gui DBus)   # the desktop portal (reduce motion, GNOME's animations switch)
else()
    set(m3e_motion_qt Gui)
endif()
m3e_part(motion
    SOURCES motion.h
    QT ${m3e_motion_qt}
)
