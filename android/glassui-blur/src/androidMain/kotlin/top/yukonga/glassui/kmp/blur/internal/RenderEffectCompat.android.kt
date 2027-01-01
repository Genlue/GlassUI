// Copyright 2026, compose-miuix-ui contributors
// SPDX-License-Identifier: Apache-2.0

package top.yukonga.glassui.kmp.blur.internal

import android.os.Build
import androidx.annotation.RequiresApi
import androidx.compose.ui.geometry.Rect
import androidx.compose.ui.graphics.Canvas
import androidx.compose.ui.graphics.RenderEffect
import androidx.compose.ui.graphics.asComposeRenderEffect
import androidx.compose.ui.graphics.nativeCanvas
import top.yukonga.glassui.kmp.material.RuntimeShader
import top.yukonga.glassui.kmp.material.asAndroidRuntimeShader

internal actual fun Canvas.rejectsTile(bounds: Rect): Boolean = nativeCanvas.quickReject(bounds.left, bounds.top, bounds.right, bounds.bottom)

@RequiresApi(Build.VERSION_CODES.S)
internal actual fun RenderEffect.withTileOrigin(x: Float, y: Float): RenderEffect {
    if (Build.VERSION.SDK_INT < Build.VERSION_CODES.S) return this
    val source = android.graphics.RenderEffect.createOffsetEffect(x, y)
    val effect = android.graphics.RenderEffect.createChainEffect(asAndroidRenderEffect(), source)
    return android.graphics.RenderEffect.createOffsetEffect(-x, -y, effect).asComposeRenderEffect()
}

@RequiresApi(Build.VERSION_CODES.S)
internal actual fun RenderEffect?.chain(other: RenderEffect): RenderEffect = if (this != null && Build.VERSION.SDK_INT >= Build.VERSION_CODES.S) {
    android.graphics.RenderEffect.createChainEffect(
        other.asAndroidRenderEffect(),
        this.asAndroidRenderEffect(),
    ).asComposeRenderEffect()
} else {
    other
}

@RequiresApi(Build.VERSION_CODES.TIRAMISU)
internal actual fun runtimeShaderEffect(
    runtimeShader: RuntimeShader,
    uniformShaderName: String,
): RenderEffect {
    check(Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU) {
        "RuntimeShader RenderEffect requires API 33+"
    }
    return android.graphics.RenderEffect.createRuntimeShaderEffect(
        runtimeShader.asAndroidRuntimeShader(),
        uniformShaderName,
    ).asComposeRenderEffect()
}
