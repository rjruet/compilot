plugins {
    id("com.android.application")
    id("org.jetbrains.kotlin.android")
}

// Release builds receive the version and signing material from the release
// workflow. Local debug builds keep the 0.1.34-preview defaults.
val releaseVersionName = System.getenv("LEKHOK_VERSION_NAME") ?: "0.1.34-preview"
val releaseVersionCode = System.getenv("LEKHOK_VERSION_CODE")?.toIntOrNull() ?: 1
val releaseKeystorePath = System.getenv("ANDROID_KEYSTORE_PATH")
val releaseKeystorePassword = System.getenv("ANDROID_KEYSTORE_PASSWORD")
val releaseKeyAlias = System.getenv("ANDROID_KEY_ALIAS")
val releaseKeyPassword = System.getenv("ANDROID_KEY_PASSWORD")
val hasReleaseKeystore = !releaseKeystorePath.isNullOrBlank() &&
    file(releaseKeystorePath).exists()

android {
    namespace = "com.lekhok.keyboard"
    compileSdk = 35

    defaultConfig {
        applicationId = "com.lekhok.keyboard"
        minSdk = 26
        targetSdk = 35
        versionCode = releaseVersionCode
        versionName = releaseVersionName
        testInstrumentationRunner = "androidx.test.runner.AndroidJUnitRunner"
    }

    signingConfigs {
        if (hasReleaseKeystore) {
            create("release") {
                storeFile = file(releaseKeystorePath!!)
                storePassword = releaseKeystorePassword
                keyAlias = releaseKeyAlias
                keyPassword = releaseKeyPassword
            }
        }
    }

    buildTypes {
        release {
            isMinifyEnabled = true
            isShrinkResources = true
            proguardFiles(
                getDefaultProguardFile("proguard-android-optimize.txt"),
                "proguard-rules.pro",
            )
            if (hasReleaseKeystore) {
                signingConfig = signingConfigs.getByName("release")
            }
        }
    }

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }

    kotlinOptions {
        jvmTarget = "17"
    }

    sourceSets {
        // Canonical cross-platform catalog lives in core/catalog.
        getByName("main").assets.srcDir("../../core/catalog")
        getByName("test").resources.srcDir("../../core/catalog")
    }
}

// The only runtime dependency is JNA, required by the UniFFI Kotlin bindings.
// No network library is packaged; the IME still declares no INTERNET permission.
dependencies {
    implementation("net.java.dev.jna:jna:5.17.0@aar")
    testImplementation("junit:junit:4.13.2")
    testImplementation("org.json:json:20240303")
    androidTestImplementation("androidx.test.ext:junit:1.2.1")
    androidTestImplementation("androidx.test:runner:1.6.2")
}
