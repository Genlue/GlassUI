// Copyright 2026, compose-miuix-ui contributors
// SPDX-License-Identifier: Apache-2.0

package top.yukonga.glassui.kmp.squircle

import top.yukonga.glassui.kmp.material.RuntimeShader
import java.util.WeakHashMap

private val shaderUniforms = WeakHashMap<RuntimeShader, SquircleUniforms>()

internal actual fun RuntimeShader.squircleUniforms(): SquircleUniforms? = synchronized(shaderUniforms) {
    shaderUniforms.getOrPut(this) { SquircleUniforms() }
}
