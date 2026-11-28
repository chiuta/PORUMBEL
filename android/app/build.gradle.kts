plugins {
    id("com.android.application")
    id("org.jetbrains.kotlin.android")
}
android {
    namespace = "ro.trom.porumbel"
    compileSdk = 35
    defaultConfig {
        applicationId = "ro.trom.porumbel"
        minSdk = 26
        targetSdk = 35
        versionCode = 7
        versionName = "0.2.0-alpha.6"
    }
    signingConfigs {
        create("ci") {
            val ks = System.getenv("PORUMBEL_KS")
            if (ks != null) {
                storeFile = file(ks)
                storePassword = System.getenv("PORUMBEL_KS_PASS")
                keyAlias = System.getenv("PORUMBEL_KEY_ALIAS")
                keyPassword = System.getenv("PORUMBEL_KEY_PASS")
            }
        }
    }
    buildTypes {
        release {
            isMinifyEnabled = false
            if (System.getenv("PORUMBEL_KS") != null) signingConfig = signingConfigs.getByName("ci")
        }
    }
    compileOptions { sourceCompatibility = JavaVersion.VERSION_17; targetCompatibility = JavaVersion.VERSION_17 }
    kotlinOptions { jvmTarget = "17" }
}
dependencies { testImplementation("junit:junit:4.13.2") }
