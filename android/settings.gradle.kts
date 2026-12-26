// Copied from octane-twitch android/settings.gradle.kts @e7d80d9
// Octane for Kick on Android TV: one app module. The Rust library is built apart, by build.sh.
pluginManagement {
    repositories {
        google()
        mavenCentral()
        gradlePluginPortal()
    }
}
dependencyResolutionManagement {
    repositoriesMode = RepositoriesMode.FAIL_ON_PROJECT_REPOS
    repositories {
        google()
        mavenCentral()
    }
}
rootProject.name = "octane-kick"
include(":app")
