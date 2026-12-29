package com.speedtv.launcher.ui.components

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.requiredSize
import androidx.compose.foundation.layout.size
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.text.TextLayoutResult
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.getUnclippedBoundsInRoot
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.unit.Density
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.height
import androidx.compose.ui.unit.width
import com.speedtv.launcher.ui.theme.LauncherTextStyles
import com.speedtv.launcher.ui.theme.LocalLauncherDimens
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Rule
import org.junit.Test

/** Exercises 4K-equivalent constraints without changing the running 1080p emulator. */
class ContentShellSizingTest {
  @get:Rule val composeTestRule = createComposeRule()

  @Composable
  private fun SizingCanvas(
    width: Int,
    height: Int,
    densityValue: Float,
    prefix: String,
    onTextLayout: (String, TextLayoutResult) -> Unit = { _, _ -> },
  ) {
    CompositionLocalProvider(LocalDensity provides Density(densityValue)) {
      ContentShell(
        Modifier.requiredSize(width.dp, height.dp).testTag("${prefix}_canvas"),
      ) {
        val d = LocalLauncherDimens.current
        BoxWithConstraints(Modifier.fillMaxSize()) {
          val side = maxWidth * d.contentSideFraction
          Box(Modifier.fillMaxSize().padding(horizontal = side)) {
            Box(Modifier.fillMaxSize().testTag("${prefix}_content"))
          }
          Box(Modifier.size(d.appIconBox).testTag("${prefix}_icon"))
          Box(Modifier.size(d.toolbarButton).testTag("${prefix}_toolbar"))
          Box(
            Modifier.align(Alignment.TopEnd).size(d.widgetRow).testTag("${prefix}_widget_row"),
          )
          Box(
            Modifier.align(Alignment.BottomStart).size(d.panelWidth).testTag("${prefix}_panel"),
          )
          Column(Modifier.fillMaxSize()) {
            Spacer(Modifier.height(148.dp * d.scale))
            Box(Modifier.size(1.dp * d.scale, 780.dp * d.scale).testTag("${prefix}_main"))
            Spacer(Modifier.height(16.dp * d.scale))
            Box(Modifier.size(1.dp * d.scale, 118.dp * d.scale).testTag("${prefix}_dock"))
          }
          Text(
            text = "Speed TV",
            style = LauncherTextStyles.brand,
            maxLines = 1,
            overflow = TextOverflow.Ellipsis,
            onTextLayout = { onTextLayout(prefix, it) },
            modifier = Modifier.align(Alignment.Center)
              .size(180.dp * d.scale, 40.dp * d.scale)
              .testTag("${prefix}_primary_text"),
          )
        }
      }
    }
  }

  private fun width(tag: String) = composeTestRule.onNodeWithTag(tag)
    .getUnclippedBoundsInRoot().width.value

  private fun height(tag: String) = composeTestRule.onNodeWithTag(tag)
    .getUnclippedBoundsInRoot().height.value

  private fun left(tag: String) = composeTestRule.onNodeWithTag(tag)
    .getUnclippedBoundsInRoot().left.value

  @Test
  fun four_k_equivalent_constraints_double_icon_and_layout_design_tokens() {
    val textLayouts = mutableMapOf<String, TextLayoutResult>()
    composeTestRule.setContent {
      Column {
        SizingCanvas(1920, 1080, 1f, "reference") { prefix, result ->
          textLayouts[prefix] = result
        }
        SizingCanvas(3840, 2160, 1f, "four_k") { prefix, result ->
          textLayouts[prefix] = result
        }
      }
    }
    composeTestRule.waitForIdle()
    composeTestRule.onNodeWithTag("reference_icon").assertIsDisplayed()

    // TV composition factor 1.35 enlarges tokens authored on the web's
    // 1920-unit canvas (1920 / 1.35 = 1422.2 design units wide).
    // Compose rounds design constraints to whole pixels (<= 0.6 px here).
    assertEquals(97.2f, width("reference_icon"), .75f)
    assertEquals(75.6f, width("reference_toolbar"), .75f)
    assertEquals(253.8f, height("reference_widget_row"), .75f)
    assertEquals(467.1f, width("reference_panel"), .75f)

    // 3840 x 2160 is exactly 2x the reference composition on each axis.
    assertEquals(194.4f, width("four_k_icon"), .75f)
    assertEquals(151.2f, width("four_k_toolbar"), .75f)
    assertEquals(507.6f, height("four_k_widget_row"), .75f)
    assertEquals(934.2f, width("four_k_panel"), .75f)
    assertEquals(width("reference_primary_text") * 2f, width("four_k_primary_text"), .01f)
    assertFalse("Reference primary label clipped", textLayouts.getValue("reference").hasVisualOverflow)
    assertFalse("4K primary label clipped", textLayouts.getValue("four_k").hasVisualOverflow)
  }

  @Test
  fun four_k_equivalent_constraints_preserve_fractional_margins_and_normalized_bounds() {
    composeTestRule.setContent {
      Column {
        SizingCanvas(1920, 1080, 1f, "reference")
        SizingCanvas(3840, 2160, 1f, "four_k")
      }
    }
    composeTestRule.waitForIdle()

    listOf("reference", "four_k").forEach { prefix ->
      val canvasWidth = width("${prefix}_canvas")
      assertEquals(1920f * if (prefix == "four_k") 2f else 1f, canvasWidth, .01f)
      // Layout works in integer physical pixels; allow the documented 2 px rounding budget.
      val roundingTolerance = 2f / canvasWidth
      assertEquals(.90f, width("${prefix}_content") / canvasWidth, roundingTolerance)
      assertEquals(
        .05f,
        (left("${prefix}_content") - left("${prefix}_canvas")) / canvasWidth,
        roundingTolerance,
      )
    }
  }

  @Test
  fun physical_1080p_icon_size_is_density_independent() {
    composeTestRule.setContent {
      Column {
        // Both canvases represent 1920 physical pixels at different densities.
        SizingCanvas(1920, 1080, 1f, "density_one")
        SizingCanvas(960, 540, 2f, "density_two")
      }
    }
    composeTestRule.waitForIdle()
    val densityOnePixels = width("density_one_icon") * 1f
    val densityTwoPixels = width("density_two_icon") * 2f
    assertEquals(97.2f, densityOnePixels, .75f)
    assertEquals(densityOnePixels, densityTwoPixels, .01f)
  }

  @Test
  fun physical_4k_icon_size_is_2x_1080p_at_either_density_mapping() {
    composeTestRule.setContent {
      Column {
        SizingCanvas(1920, 1080, 1f, "hd")
        SizingCanvas(3840, 2160, 1f, "four_k_density_one")
        SizingCanvas(1920, 1080, 2f, "four_k_density_two")
      }
    }
    composeTestRule.waitForIdle()
    val hdPixels = width("hd_icon")
    val fourKDensityOnePixels = width("four_k_density_one_icon")
    val fourKDensityTwoPixels = width("four_k_density_two_icon") * 2f
    assertEquals(hdPixels * 2f, fourKDensityOnePixels, .01f)
    assertEquals(hdPixels * 2f, fourKDensityTwoPixels, .01f)
  }
}
