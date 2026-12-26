plugins {
    id("com.android.application") version "8.13.2"
    id("com.android.library") version "8.13.2" apply false
    id("org.jetbrains.kotlin.android") version "2.2.10"
}

val rustAbis = providers.gradleProperty("galleryAbis")
    .orElse("arm64-v8a,x86_64").get().split(',').map(String::trim)
val rustLibraries = layout.buildDirectory.dir("generated/galleryJniLibs")

android {
    namespace = "dev.materialslint.gallery"
    compileSdk = 36

    defaultConfig {
        applicationId = "dev.materialslint.gallery"
        minSdk = 26
        targetSdk = 36
        versionCode = 1
        versionName = "0.1.0"
        ndk.abiFilters += rustAbis
    }

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }
    kotlinOptions {
        jvmTarget = "17"
    }
    sourceSets.named("main") {
        jniLibs.srcDir(rustLibraries)
    }
}

dependencies {
    implementation(project(":material-slint-android"))
    implementation("androidx.games:games-activity:4.4.2")
    implementation("androidx.appcompat:appcompat:1.7.0")
}

val sdkDirectory = androidComponents.sdkComponents.sdkDirectory
val buildRust by tasks.registering(Exec::class) {
    workingDir = rootProject.projectDir.resolve("../..")
    val targets = rustAbis.flatMap { listOf("-t", it) }
    // Keep the debug profile without shipping Rust's debug sections in the APK.
    commandLine(
        listOf("cargo", "ndk") + targets +
            listOf("--platform", "26", "-o", rustLibraries.get().asFile.absolutePath,
                "rustc", "--lib", "-p", "material-slint-gallery-android", "--", "-C", "strip=debuginfo")
    )
    doFirst {
        environment("ANDROID_HOME", sdkDirectory.get().asFile.absolutePath)
    }
}

tasks.named("preBuild") {
    dependsOn(buildRust)
}
