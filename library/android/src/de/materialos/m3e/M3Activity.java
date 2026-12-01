// Activity of every MaterialOS app. Its only job: keep the app's window style.
//
// Qt sets its own default theme when the activity starts and so replaces the one from the manifest (seen in
// the Qt calculator). Setting the app's style (res/values/styles.xml: M3Theme – edge to edge, transparent system
// bars, background in the system's colors) again before Qt starts keeps it. No other logic here.

package de.materialos.m3e;

import android.os.Bundle;

import org.qtproject.qt.android.bindings.QtActivity;

public class M3Activity extends QtActivity {
    @Override
    public void onCreate(Bundle savedInstanceState) {
        int theme = getResources().getIdentifier("M3Theme", "style", getPackageName());
        if (theme != 0) setTheme(theme);
        super.onCreate(savedInstanceState);
    }
}
