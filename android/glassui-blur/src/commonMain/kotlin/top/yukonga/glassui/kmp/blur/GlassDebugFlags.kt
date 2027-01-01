// TEMPORARY diagnostic switches — to be removed before final.
package top.yukonga.glassui.kmp.blur

object GlassDebug {
    var flags: Set<String> = emptySet()
    fun on(name: String): Boolean = name in flags
}
