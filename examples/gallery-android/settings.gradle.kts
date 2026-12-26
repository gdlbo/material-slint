pluginManagement {
    repositories {
        google()
        mavenCentral()
        gradlePluginPortal()
    }
}

dependencyResolutionManagement {
    repositories {
        google()
        mavenCentral()
    }
}

rootProject.name = "material-slint-gallery-android"
include(":material-slint-android")
project(":material-slint-android").projectDir = file("../../android")
