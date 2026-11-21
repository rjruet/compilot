# Lekhok is a programmatic IME; keep the service and its view classes reachable
# from the manifest and the platform.
-keep class com.lekhok.keyboard.** { *; }
-keepattributes *Annotation*
