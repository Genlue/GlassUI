// Copyright 2025, compose-miuix-ui contributors
// SPDX-License-Identifier: Apache-2.0

object BuildConfig {
    const val LIBRARY_VERSION = "0.9.5"
    const val LIBRARY_ID = "top.yukonga.glassui.kmp"
    const val APPLICATION_NAME = "GlassUI"
    const val APPLICATION_VERSION_NAME = "1.1.0"
    const val APPLICATION_ID = "com.glassui.gallery"
    const val APPLICATION_SHARED_ID = "top.yukonga.glassui.shared"
    const val COMPILE_SDK = 37
    const val COMPILE_SDK_MINOR = 2
    const val TARGET_SDK = 37
    const val MIN_SDK = 24
    const val BUILD_TOOLS_VERSION = "37.0.0"
    const val JDK_VERSION = 21
}

fun org.gradle.api.Project.getGitVersionCode(): Int {
    val result = providers.exec {
        workingDir = rootProject.projectDir
        commandLine("git", "rev-list", "--count", "HEAD")
        isIgnoreExitValue = true
    }
    return if (result.result.get().exitValue == 0) {
        result.standardOutput.asText.get().trim().toIntOrNull()?.coerceAtLeast(1) ?: 1
    } else {
        1
    }
}

fun org.gradle.api.Project.getGitHashShort(): String {
    val result = providers.exec {
        workingDir = rootProject.projectDir
        commandLine("git", "rev-parse", "--short", "HEAD")
        isIgnoreExitValue = true
    }
    return if (result.result.get().exitValue == 0) {
        result.standardOutput.asText.get().trim().ifEmpty { "unknown" }
    } else {
        "unknown"
    }
}