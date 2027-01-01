plugins {
  id("com.android.application")
}

// The fixture is a throwaway signing identity: it only publishes QA rows and must never
// share the launcher's key. Point QA_KEYSTORE_PATH at a throwaway keystore when the
// machine's ~/.android/debug.keystore is unavailable (CI, sandboxed shells).
val qaKeystore = System.getenv("QA_KEYSTORE_PATH")?.let { file(it) }
val qaStorePass = System.getenv("QA_KEYSTORE_PASS") ?: "android"
val qaKeyAlias = System.getenv("QA_KEY_ALIAS") ?: "qa"

android {
  namespace = "com.speedtv.qa.mediafixture"
  compileSdk = 36
  defaultConfig {
    applicationId = "com.speedtv.qa.mediafixture"
    minSdk = 26
    targetSdk = 36
    versionCode = 1
    versionName = "1.0"
  }
  buildFeatures {
    aidl = false
    buildConfig = false
    shaders = false
  }
  signingConfigs {
    if (qaKeystore != null) {
      create("qa") {
        storeFile = qaKeystore
        storePassword = qaStorePass
        keyAlias = qaKeyAlias
        keyPassword = qaStorePass
      }
    }
  }
  buildTypes {
    getByName("debug") {
      if (qaKeystore != null) signingConfig = signingConfigs.getByName("qa")
    }
    getByName("release") {
      if (qaKeystore != null) signingConfig = signingConfigs.getByName("qa")
    }
  }
}

dependencies {
  implementation("androidx.tvprovider:tvprovider:1.1.0")
}
