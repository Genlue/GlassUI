// Copyright 2025, compose-miuix-ui contributors
// SPDX-License-Identifier: Apache-2.0

plugins {
    alias(libs.plugins.androidKotlinMultiplatformLibrary)
    alias(libs.plugins.baselineprofile)
    alias(libs.plugins.composeCompiler)
    alias(libs.plugins.composeMultiplatform)
    alias(libs.plugins.dokka)
    alias(libs.plugins.kotlinMultiplatform)
    id("module.kotlin-jvm-toolchain")
    id("module.publication")
    id("module.spotless")
}

glassuiPublication {
    description.set("A UI library for Compose Multiplatform")
}

kotlin {
    withSourcesJar(true)

    android {
        buildToolsVersion = BuildConfig.BUILD_TOOLS_VERSION
        compileSdk {
            version =
                release(BuildConfig.COMPILE_SDK) {
                    minorApiLevel = BuildConfig.COMPILE_SDK_MINOR
                }
        }
        minSdk = BuildConfig.MIN_SDK
        namespace = "${BuildConfig.LIBRARY_ID}.ui"
        withHostTest {}
    }

    jvm("desktop")

    iosArm64()
    iosSimulatorArm64()
    macosArm64()

    wasmJs {
        browser()
    }

    js {
        browser()
    }

    applyGlassSourceSetHierarchy()

    sourceSets {
        commonTest.dependencies {
            implementation(kotlin("test"))
        }

        named("desktopTest") {
            dependencies {
                implementation(libs.jetbrains.compose.ui.test)
            }
        }

        commonMain.dependencies {
            api(projects.glassuiCore)
            api(projects.glassuiSquircle)
            api(libs.jetbrains.compose.foundation)
            implementation(projects.glassuiIconsSymbol)
            implementation(libs.androidx.navigationevent)
            implementation(libs.jetbrains.compose.window.size)
        }
    }
}

baselineProfile {
    filter {
        include("top.yukonga.glassui.kmp.**")
    }
}

fun baselineProfilePath(module: String): Provider<String> =
    providers.provider {
        rootProject.layout.projectDirectory
            .file("$module/src/androidMain/baselineProfiles/baseline-prof.txt")
            .asFile.absolutePath
    }

val convertBaselineProfile =
    tasks.register<ConvertBaselineProfileTask>("convertBaselineProfile") {
        description = "convertBaselineProfile"
        inputFile.convention(
            provider {
                val generatedUiProfile = layout.projectDirectory.file("src/androidMain/generated/baselineProfiles/baseline-prof.txt")
                val generatedExampleProfile =
                    rootProject.layout.projectDirectory.file(
                        "example/android/src/release/generated/baselineProfiles/baseline-prof.txt",
                    )
                if (generatedUiProfile.asFile.exists()) generatedUiProfile else generatedExampleProfile
            },
        )
        outputFile.set(
            layout.projectDirectory.file("src/androidMain/baselineProfiles/baseline-prof.txt"),
        )
        targetPackage.set("top/yukonga/glassui/kmp/")
        excludePackages.set(
            listOf(
                "top/yukonga/glassui/kmp/icon/symbol/",
                "top/yukonga/glassui/kmp/shared/",
            ),
        )
        additionalOutputs.put("top/yukonga/glassui/kmp/preference/", baselineProfilePath("glassui-preference"))
        additionalOutputs.put("top/yukonga/glassui/kmp/menu/", baselineProfilePath("glassui-preference"))
        additionalOutputs.put("top/yukonga/glassui/kmp/popup/", baselineProfilePath("glassui-preference"))
        additionalOutputs.put("top/yukonga/glassui/kmp/blur/", baselineProfilePath("glassui-blur"))
        additionalOutputs.put("top/yukonga/glassui/kmp/nav/", baselineProfilePath("glassui-nav"))
        additionalOutputs.put("top/yukonga/glassui/kmp/material/", baselineProfilePath("glassui-material"))
        additionalOutputs.put("top/yukonga/glassui/kmp/squircle/", baselineProfilePath("glassui-squircle"))
        additionalOutputs.put("top/yukonga/glassui/kmp/glass/", baselineProfilePath("glassui-glass"))
        additionalOutputs.put("top/yukonga/glassui/kmp/symbol/", baselineProfilePath("glassui-icons-symbol"))
    }

tasks.matching { it.name == "generateBaselineProfile" }.configureEach {
    finalizedBy(convertBaselineProfile)
}

dependencies {
    baselineProfile(projects.baselineprofile)
}
