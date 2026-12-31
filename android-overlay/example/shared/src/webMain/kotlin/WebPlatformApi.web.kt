// Copyright 2025, compose-miuix-ui contributors
// SPDX-License-Identifier: Apache-2.0

@OptIn(ExperimentalWasmJsInterop::class)
@JsFun(
    """
        function hideLoading() {
            if (window.__glassuiLoading) {
                window.__glassuiLoading.finish();
            } else {
                const el = document.getElementById('loading');
                if (el) el.style.display = 'none';
            }
        }
    """,
)
private external fun hideLoading()

fun platformHideLoading() = hideLoading()
