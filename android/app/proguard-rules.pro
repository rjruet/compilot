# Lekhok is a programmatic IME; keep the service and its view classes reachable
# from the manifest and the platform.
-keep class com.lekhok.keyboard.** { *; }

# UniFFI bindings and JNA's native dispatch are reached by reflection/native
# names; shrinking them breaks the bridge only in release builds.
-keep class com.lekhok.core.** { *; }
-keep class com.sun.jna.** { *; }
-dontwarn com.sun.jna.**

-keepattributes *Annotation*
