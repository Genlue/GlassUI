// Copyright 2026, compose-miuix-ui contributors
// SPDX-License-Identifier: Apache-2.0

package component

import LocalNavigator
import androidx.compose.foundation.lazy.LazyListScope
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import navigation.Route
import top.yukonga.glassui.kmp.basic.CardDefaults
import top.yukonga.glassui.kmp.basic.SmallTitle
import top.yukonga.glassui.kmp.nav.transition.NavTransitionCorners
import top.yukonga.glassui.kmp.nav.transition.navTransitionSource
import top.yukonga.glassui.kmp.preference.ArrowPreference
import top.yukonga.glassui.kmp.theme.GlassTheme
import kotlin.random.Random

fun LazyListScope.otherPageSection() {
    item(key = "otherTitle") {
        SmallTitle(text = "其他测试")
    }
    groupedCardItems(
        keyPrefix = "other",
        outerTopPadding = 0.dp,
        outerBottomPadding = 0.dp,
        items = listOf(
            CardItem("navigationTest") {
                val navigator = LocalNavigator.current
                val destination = Route.Navigation(rememberSaveable { Random.nextLong().toString() })
                ArrowPreference(
                    title = "导航测试",
                    summary = "跳转到导航测试页面",
                    modifier = Modifier.navTransitionSource(
                        destination,
                        containerColor = GlassTheme.colorScheme.surfaceContainer,
                        corners = NavTransitionCorners(CardDefaults.CornerRadius, CardDefaults.CornerRadius, 0.dp, 0.dp),
                        sourceKey = "navigationTest",
                    ),
                    onClick = { navigator.push(destination) },
                )
            },
            CardItem("multiScaffoldTest") {
                val navigator = LocalNavigator.current
                ArrowPreference(
                    title = "多脚手架测试",
                    summary = "跳转到多脚手架页面",
                    modifier = Modifier.navTransitionSource(Route.MultiScaffold, containerColor = GlassTheme.colorScheme.surfaceContainer, cornerRadius = 0.dp, sourceKey = "multiScaffoldTest"),
                    onClick = { navigator.push(Route.MultiScaffold) },
                )
            },
            CardItem("nestedNavTest") {
                val navigator = LocalNavigator.current
                ArrowPreference(
                    title = "嵌套导航测试",
                    summary = "条目内嵌 NavDisplay",
                    modifier = Modifier.navTransitionSource(Route.NestedNav, containerColor = GlassTheme.colorScheme.surfaceContainer, cornerRadius = 0.dp, sourceKey = "nestedNavTest"),
                    onClick = { navigator.push(Route.NestedNav) },
                )
            },
            CardItem("overscrollLoadMoreTest") {
                val navigator = LocalNavigator.current
                ArrowPreference(
                    title = "回弹与加载更多测试",
                    summary = "滑到底部后继续滑动触发",
                    modifier = Modifier.navTransitionSource(
                        Route.OverscrollLoadMore,
                        containerColor = GlassTheme.colorScheme.surfaceContainer,
                        corners = NavTransitionCorners(0.dp, 0.dp, CardDefaults.CornerRadius, CardDefaults.CornerRadius),
                        sourceKey = "overscrollLoadMoreTest",
                    ),
                    onClick = { navigator.push(Route.OverscrollLoadMore) },
                )
            },
        ),
    )
}
