package com.speedtv.launcher.ui

import com.speedtv.launcher.clock.ClockSnapshot
import com.speedtv.launcher.clock.LauncherClock
import com.speedtv.launcher.data.HomeTab
import com.speedtv.launcher.data.LauncherCatalog
import com.speedtv.launcher.data.LauncherPreferences
import com.speedtv.launcher.data.LauncherPreferencesStore
import com.speedtv.launcher.data.WallpaperId
import com.speedtv.launcher.data.WidgetId
import com.speedtv.launcher.runtime.domain.ActionResult
import com.speedtv.launcher.runtime.domain.AsyncValue
import com.speedtv.launcher.runtime.domain.LayoutWriteResult
import com.speedtv.launcher.runtime.domain.LauncherRepository
import com.speedtv.launcher.runtime.domain.LauncherSnapshot
import com.speedtv.launcher.runtime.domain.ProviderError
import com.speedtv.launcher.runtime.domain.ProviderErrorReason
import com.speedtv.launcher.runtime.domain.WidgetLayout
import com.speedtv.launcher.runtime.domain.WidgetLayoutCapabilities
import com.speedtv.launcher.runtime.domain.model.MediaItem
import com.speedtv.launcher.ui.focus.FocusId
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.async
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.emptyFlow
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.flow.flowOf
import kotlinx.coroutines.test.UnconfinedTestDispatcher
import kotlinx.coroutines.test.advanceUntilIdle
import kotlinx.coroutines.test.resetMain
import kotlinx.coroutines.test.runTest
import kotlinx.coroutines.test.setMain
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Test

@OptIn(ExperimentalCoroutinesApi::class)
class LauncherViewModelTest {
  private val dispatcher = UnconfinedTestDispatcher()

  @Before fun setUpMain() = Dispatchers.setMain(dispatcher)
  @After fun resetMain() = Dispatchers.resetMain()

  private class FakeStore(
    var saved: LauncherPreferences = LauncherPreferences(),
  ) : LauncherPreferencesStore {
    val widgetWrites = mutableListOf<List<WidgetId>>()
    val wallpaperWrites = mutableListOf<WallpaperId>()

    override suspend fun read(): LauncherPreferences = saved
    override suspend fun setWallpaper(id: WallpaperId) {
      wallpaperWrites += id
      saved = saved.copy(wallpaperId = id)
    }
    override suspend fun setEnabledWidgets(ids: List<WidgetId>) {
      widgetWrites += ids
      saved = saved.copy(enabledWidgetIds = ids)
    }
  }

  private class FakeClock(
    override val ticks: Flow<Long> = emptyFlow(),
  ) : LauncherClock {
    override fun snapshot(epochMillis: Long) = ClockSnapshot(
      epochMillis = epochMillis,
      time = "09:08",
      seconds = "07",
      shortDate = "Tue, Dec 29",
      weekday = "Tuesday",
      monthYear = "December 2026",
      calendarCells = emptyList(),
    )
  }

  private fun viewModel(
    store: FakeStore = FakeStore(),
    clock: LauncherClock = FakeClock(),
  ) = LauncherViewModel(store, clock)

  private class FakeRepository(
    private val snapshot: LauncherSnapshot,
  ) : LauncherRepository {
    override fun observeSnapshot(): Flow<LauncherSnapshot> = flowOf(snapshot)
    override fun observeWidgetLayout(): Flow<AsyncValue<WidgetLayout>> = emptyFlow()
    override fun layoutCapabilities(): Flow<WidgetLayoutCapabilities> =
      flowOf(WidgetLayoutCapabilities(canReorder = false))
    override suspend fun replaceWidgetLayout(
      orderedIds: List<WidgetId>,
      expectedRevision: Long?,
    ): LayoutWriteResult = LayoutWriteResult.Failure(ProviderError(ProviderErrorReason.UNAVAILABLE, "read-only"))
    override suspend fun launchApp(id: String): ActionResult = unavailable()
    override suspend fun openMedia(item: MediaItem): ActionResult = unavailable()
    override suspend fun selectInput(id: String): ActionResult = unavailable()
    private fun unavailable() = ActionResult.Failure(ProviderError(ProviderErrorReason.UNAVAILABLE, "read-only"))
  }

  @Test
  fun `ready defaults match first launch Home contract`() = runTest {
    val vm = viewModel()
    advanceUntilIdle()
    val state = vm.uiState.value
    assertTrue(state.isReady)
    assertEquals(HomeTab.HOME, state.selectedTab)
    assertEquals(WallpaperId.SPECTRUM, state.wallpaperId)
    assertEquals(emptyList<WidgetId>(), state.enabledWidgetIds)
    // Home is wallpaper + widgets only; with no widgets, focus starts on the toolbar tab.
    assertEquals(FocusId.TabHome, state.focusedId)
    assertEquals(LauncherOverlay.None, state.overlay)
    assertFalse(state.dockExpanded)
  }

  @Test
  fun `media focus pages continue watching and recommendations incrementally`() = runTest {
    val template = LauncherCatalog.continueWatching.first()
    val content = LauncherCatalog.content.copy(
      continueWatching = (1..30).map { template.copy(id = "watch-$it") },
      recommendations = (1..40).map { template.copy(id = "rec-$it") },
    )
    val vm = LauncherViewModel(FakeStore(), FakeClock(), content)
    assertEquals(MEDIA_PAGE_SIZE, vm.uiState.value.watchNextLimit)
    assertEquals(MEDIA_PAGE_SIZE, vm.uiState.value.recommendationLimit)

    // Near the end of the first page -> both rows grow so vertical moves land on composed cards.
    vm.onAction(LauncherAction.FocusChanged(FocusId.Media("watch-7")))
    assertEquals(16, vm.uiState.value.watchNextLimit)
    assertEquals(16, vm.uiState.value.recommendationLimit)

    // Jumping far down a row loads enough pages to cover the target in both rows.
    vm.onAction(LauncherAction.FocusChanged(FocusId.Media("watch-25")))
    assertEquals(32, vm.uiState.value.watchNextLimit)
    assertEquals(32, vm.uiState.value.recommendationLimit)
    vm.onAction(LauncherAction.FocusChanged(FocusId.Media("rec-35")))
    assertEquals(42, vm.uiState.value.recommendationLimit)
    assertEquals(42, vm.uiState.value.watchNextLimit)
  }

  @Test
  fun `saved wallpaper ordered widgets and clock restore into state`() = runTest {
    val savedWidgets = listOf(WidgetId.PHOTO_GALLERY, WidgetId.MINI_CLOCK, WidgetId.WEATHER)
    val store = FakeStore(LauncherPreferences(WallpaperId.GRAPHITE, savedWidgets))
    val vm = viewModel(store, FakeClock(flowOf(1234L)))
    advanceUntilIdle()
    assertEquals(WallpaperId.GRAPHITE, vm.uiState.value.wallpaperId)
    assertEquals(savedWidgets, vm.uiState.value.enabledWidgetIds)
    assertEquals("09:08", vm.uiState.value.clock?.time)
    assertEquals(1234L, vm.uiState.value.clock?.epochMillis)
    assertEquals(HomeTab.HOME, vm.uiState.value.selectedTab)
    assertEquals(FocusId.TabHome, vm.uiState.value.focusedId)
  }

  @Test
  fun `moving along the toolbar only moves focus and Center enters the selected tab's content`() = runTest {
    val vm = viewModel()
    vm.onAction(LauncherAction.FocusChanged(FocusId.TabHome))
    vm.onAction(LauncherAction.NavigateToolbar(1))
    // Focus highlights Watching, but the active tab stays Home until OK/Center selects it.
    assertEquals(FocusId.TabWatching, vm.uiState.value.focusedId)
    assertEquals(HomeTab.HOME, vm.uiState.value.selectedTab)
    // Passing over Gaming/IPTV tabs while walking the toolbar must not activate them.
    vm.onAction(LauncherAction.NavigateToolbar(1))
    vm.onAction(LauncherAction.NavigateToolbar(1))
    vm.onAction(LauncherAction.NavigateToolbar(1))
    assertEquals(FocusId.TabGaming, vm.uiState.value.focusedId)
    assertEquals(HomeTab.HOME, vm.uiState.value.selectedTab)

    vm.onAction(LauncherAction.SelectTab(HomeTab.CONTINUE_WATCHING, moveToContent = true))
    assertEquals(FocusId.Media("dune"), vm.uiState.value.focusedId)
    vm.onAction(LauncherAction.FocusChanged(FocusId.Media("batman")))
    vm.onAction(LauncherAction.FocusChanged(FocusId.TabHome))
    vm.onAction(LauncherAction.SelectTab(HomeTab.HOME, moveToContent = true))
    // No widgets are enabled in this fixture, so Home falls back to its toolbar tab.
    assertEquals(FocusId.TabHome, vm.uiState.value.focusedId)
    vm.onAction(LauncherAction.FocusChanged(FocusId.TabWatching))
    vm.onAction(LauncherAction.SelectTab(HomeTab.CONTINUE_WATCHING, moveToContent = true))
    assertEquals(FocusId.Media("batman"), vm.uiState.value.focusedId)
  }

  @Test
  fun `right panels are mutually exclusive and return to their toolbar invoker`() = runTest {
    val vm = viewModel()
    vm.onAction(LauncherAction.OpenWallpaperPanel)
    assertEquals(LauncherOverlay.WallpaperPanel(FocusId.ToolbarWallpaper), vm.uiState.value.overlay)
    assertEquals(FocusId.WallpaperChoice(WallpaperId.SPECTRUM), vm.uiState.value.focusedId)

    vm.onAction(LauncherAction.OpenWidgetPanel)
    assertTrue(vm.uiState.value.overlay is LauncherOverlay.WallpaperPanel)
    vm.onAction(LauncherAction.FocusChanged(FocusId.ToolbarWidgets))
    assertEquals(FocusId.WallpaperChoice(WallpaperId.SPECTRUM), vm.uiState.value.focusedId)

    vm.onAction(LauncherAction.CloseOverlay)
    assertTrue(vm.uiState.value.overlayClosing)
    vm.onAction(LauncherAction.OpenAppLibrary)
    assertTrue(vm.uiState.value.overlay is LauncherOverlay.WallpaperPanel)
    vm.onAction(LauncherAction.OverlayExitFinished(FocusId.ToolbarWallpaper))
    assertEquals(LauncherOverlay.None, vm.uiState.value.overlay)
    assertFalse(vm.uiState.value.overlayClosing)
    assertEquals(FocusId.ToolbarWallpaper, vm.uiState.value.focusedId)
  }

  @Test
  fun `app library starts at Netflix and closing restores expanded Dock library`() = runTest {
    val vm = viewModel()
    vm.onAction(LauncherAction.OpenAppLibrary)
    assertEquals(LauncherOverlay.AppLibrary, vm.uiState.value.overlay)
    assertEquals(FocusId.LibraryApp("netflix"), vm.uiState.value.focusedId)
    assertFalse(vm.uiState.value.dockExpanded)

    vm.onAction(LauncherAction.CloseOverlay)
    vm.onAction(LauncherAction.OverlayExitFinished(FocusId.DockLibrary))
    assertEquals(LauncherOverlay.None, vm.uiState.value.overlay)
    assertEquals(FocusId.DockLibrary, vm.uiState.value.focusedId)
    assertTrue(vm.uiState.value.dockExpanded)
    vm.onAction(LauncherAction.FocusChanged(FocusId.Input("hdmi1")))
    assertFalse(vm.uiState.value.dockExpanded)
  }

  @Test
  fun `widget additions append removals preserve order and stale focus falls back`() = runTest {
    val store = FakeStore()
    val vm = viewModel(store)
    vm.onAction(LauncherAction.ToggleWidget(WidgetId.PHOTO_GALLERY))
    vm.onAction(LauncherAction.ToggleWidget(WidgetId.WEATHER))
    vm.onAction(LauncherAction.ToggleWidget(WidgetId.MINI_CLOCK))
    assertEquals(
      listOf(WidgetId.PHOTO_GALLERY, WidgetId.WEATHER, WidgetId.MINI_CLOCK),
      vm.uiState.value.enabledWidgetIds,
    )

    vm.onAction(LauncherAction.FocusChanged(FocusId.HomeWidget(WidgetId.WEATHER)))
    vm.onAction(LauncherAction.ToggleWidget(WidgetId.WEATHER))
    assertEquals(listOf(WidgetId.PHOTO_GALLERY, WidgetId.MINI_CLOCK), vm.uiState.value.enabledWidgetIds)
    assertEquals(FocusId.HomeWidget(WidgetId.PHOTO_GALLERY), vm.uiState.value.lastHomeContentFocus)
    advanceUntilIdle()
    assertEquals(
      listOf(WidgetId.PHOTO_GALLERY, WidgetId.MINI_CLOCK),
      store.widgetWrites.last(),
    )
  }

  @Test
  fun `wallpaper selection is optimistic and persists blank`() = runTest {
    val store = FakeStore()
    val vm = viewModel(store)
    vm.onAction(LauncherAction.ChooseWallpaper(WallpaperId.GRAPHITE))
    assertEquals(WallpaperId.GRAPHITE, vm.uiState.value.wallpaperId)
    advanceUntilIdle()
    assertEquals(listOf(WallpaperId.GRAPHITE), store.wallpaperWrites)
  }

  @Test
  fun `answered empty continue watching section replaces the sample cards`() = runTest {
    // A device whose TvProvider answers with no Watch Next rows shows the real empty state.
    val answeredEmpty = LauncherViewModel(
      FakeStore(),
      FakeClock(),
      LauncherCatalog.content,
      FakeRepository(
        LauncherSnapshot(
          continueWatching = AsyncValue.Success(emptyList(), "tvprovider-watch-next", 1L),
        ),
      ),
    )
    advanceUntilIdle()
    assertTrue(LauncherCatalog.continueWatching.isNotEmpty())
    assertEquals(emptyList<MediaItem>(), answeredEmpty.uiState.value.content.continueWatching)

    // While the section is still resolving the placeholder stays on screen instead of blanking.
    val resolving = LauncherViewModel(
      FakeStore(),
      FakeClock(),
      LauncherCatalog.content,
      FakeRepository(LauncherSnapshot(continueWatching = AsyncValue.Loading())),
    )
    advanceUntilIdle()
    assertEquals(LauncherCatalog.continueWatching, resolving.uiState.value.content.continueWatching)
  }

  @Test
  fun `activations emit deterministic one shot local feedback`() = runTest {
    val vm = viewModel()

    suspend fun assertToast(action: LauncherAction, message: String) {
      val effect = async { vm.effects.first() }
      vm.onAction(action)
      assertEquals(LauncherEffect.ShowToast(message), effect.await())
    }

    assertToast(LauncherAction.ActivateApp("netflix"), "Opening Netflix")
    assertToast(LauncherAction.ActivateInput("hdmi1"), "Switching to HDMI 1 · PlayStation 5")
    assertToast(LauncherAction.ActivateMedia("dune"), "Resuming Dune: Part Two")
    assertToast(LauncherAction.ActivateWidget(WidgetId.GROK), "Grok is ready for your question")
    assertToast(LauncherAction.ActivateWidget(WidgetId.PHOTO_GALLERY), "Photo gallery · 4 photos")
    assertToast(LauncherAction.OpenSearch, "Search isn't available on this TV")
    assertToast(LauncherAction.OpenSettings, "Settings aren't available on this TV")
    assertToast(LauncherAction.SearchUnavailable, "Search is not available in this mock")
    assertToast(LauncherAction.SettingsUnavailable, "Settings are not available in this mock")
  }
}
