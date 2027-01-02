package top.yukonga.glassui.kmp.material

import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.TextUnit
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import top.yukonga.glassui.kmp.material.internal.DesignContractGenerated

/**
 * Public facade exposing the cross-platform design contract tokens generated from
 * `design-contract/contract.v1.json` (single source of truth for typography, spacing & shapes).
 */
object DesignContract {
    const val SchemaVersion: String = DesignContractGenerated.SCHEMA_VERSION

    object Typography {
        val LargeTitle: TextUnit = DesignContractGenerated.TYPOGRAPHY_LARGE_TITLE_SP.sp
        val Title1: TextUnit = DesignContractGenerated.TYPOGRAPHY_TITLE1_SP.sp
        val Title2: TextUnit = DesignContractGenerated.TYPOGRAPHY_TITLE2_SP.sp
        val Title3: TextUnit = DesignContractGenerated.TYPOGRAPHY_TITLE3_SP.sp
        val Headline: TextUnit = DesignContractGenerated.TYPOGRAPHY_HEADLINE_SP.sp
        val Body: TextUnit = DesignContractGenerated.TYPOGRAPHY_BODY_SP.sp
        val Callout: TextUnit = DesignContractGenerated.TYPOGRAPHY_CALLOUT_SP.sp
        val Subheadline: TextUnit = DesignContractGenerated.TYPOGRAPHY_SUBHEADLINE_SP.sp
        val Footnote: TextUnit = DesignContractGenerated.TYPOGRAPHY_FOOTNOTE_SP.sp
        val Caption1: TextUnit = DesignContractGenerated.TYPOGRAPHY_CAPTION1_SP.sp
        val Caption2: TextUnit = DesignContractGenerated.TYPOGRAPHY_CAPTION2_SP.sp
    }

    object Spacing {
        val XXS: Dp = DesignContractGenerated.SPACING_XXS_DP.dp
        val XS: Dp = DesignContractGenerated.SPACING_XS_DP.dp
        val SM: Dp = DesignContractGenerated.SPACING_SM_DP.dp
        val MD: Dp = DesignContractGenerated.SPACING_MD_DP.dp
        val LG: Dp = DesignContractGenerated.SPACING_LG_DP.dp
        val XL: Dp = DesignContractGenerated.SPACING_XL_DP.dp
        val XXL: Dp = DesignContractGenerated.SPACING_XXL_DP.dp
    }

    object Shapes {
        val ControlRadius: Dp = DesignContractGenerated.SHAPE_CONTROL_RADIUS_DP.dp
        val CardRadius: Dp = DesignContractGenerated.SHAPE_CARD_RADIUS_DP.dp
        val PopoverRadius: Dp = DesignContractGenerated.SHAPE_POPOVER_RADIUS_DP.dp
        val SheetRadius: Dp = DesignContractGenerated.SHAPE_SHEET_RADIUS_DP.dp
    }
}
