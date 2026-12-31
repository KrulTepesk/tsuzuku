import java.io.File

plugins {
    id("com.android.application")
    id("org.jetbrains.kotlin.android")
}

android {
    namespace = "com.krul.tsuzuku"
    compileSdk = 35

    defaultConfig {
        applicationId = "com.krul.tsuzuku"
        minSdk = 29
        targetSdk = 35
        // a mesma versao do PC (0.23.0 vira o codigo 2300)
        val v = (project.findProperty("versao") as String?) ?: "0.0.1"
        val (a, b, c) = v.split(".").map { it.toInt() }
        versionCode = a * 1000000 + b * 1000 + c
        versionName = v
        ndk { abiFilters += (project.findProperty("abis") as String? ?: "arm64-v8a").split(",") }
    }

    signingConfigs {
        // toda versao precisa da MESMA chave, senao o Android recusa a atualizacao
        create("tsuzuku") {
            System.getenv("CHAVE_ARQUIVO")?.takeIf { File(it).exists() }?.let {
                storeFile = File(it)
                storePassword = System.getenv("CHAVE_SENHA")
                keyAlias = "tsuzuku"
                keyPassword = System.getenv("CHAVE_SENHA")
            }
        }
    }
    buildTypes {
        release {
            isMinifyEnabled = true
            isShrinkResources = true
            proguardFiles(getDefaultProguardFile("proguard-android-optimize.txt"), "proguard.txt")
            signingConfig = signingConfigs.getByName(if (System.getenv("CHAVE_ARQUIVO") != null) "tsuzuku" else "debug")
        }
    }
    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }
    kotlinOptions { jvmTarget = "17" }
    lint { abortOnError = false }
    // o nucleo em Rust, compilado antes (celular/nucleo), entra por aqui
    sourceSets { getByName("main") { jniLibs.srcDirs("libs") } }
}

dependencies {
    implementation("androidx.core:core:1.13.1")
    implementation("com.journeyapps:zxing-android-embedded:4.3.0") { isTransitive = false }
    implementation("com.google.zxing:core:3.5.3")
}
