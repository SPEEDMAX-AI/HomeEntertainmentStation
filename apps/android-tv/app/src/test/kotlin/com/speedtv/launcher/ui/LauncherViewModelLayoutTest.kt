package com.speedtv.launcher.ui

import androidx.lifecycle.ViewModelProvider
import androidx.lifecycle.ViewModelStore
import com.speedtv.launcher.clock.ClockSnapshot
import com.speedtv.launcher.clock.LauncherClock
import com.speedtv.launcher.data.LauncherPreferences
import com.speedtv.launcher.data.LauncherPreferencesStore
import com.speedtv.launcher.data.WallpaperId
import com.speedtv.launcher.data.WidgetId
import com.speedtv.launcher.runtime.domain.ActionResult
import com.speedtv.launcher.runtime.domain.AsyncValue
import com.speedtv.launcher.runtime.domain.LauncherRepository
import com.speedtv.launcher.runtime.domain.LauncherSnapshot
import com.speedtv.launcher.runtime.domain.LayoutWriteResult
import com.speedtv.launcher.runtime.domain.ProviderError
import com.speedtv.launcher.runtime.domain.ProviderErrorReason
import com.speedtv.launcher.runtime.domain.WidgetLayout
import com.speedtv.launcher.runtime.domain.WidgetLayoutCapabilities
import com.speedtv.launcher.runtime.domain.model.MediaItem
import com.speedtv.launcher.ui.focus.FocusId
import kotlinx.coroutines.CompletableDeferred
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.emptyFlow
import kotlinx.coroutines.test.StandardTestDispatcher
import kotlinx.coroutines.test.advanceTimeBy
import kotlinx.coroutines.test.resetMain
import kotlinx.coroutines.test.runCurrent
import kotlinx.coroutines.test.runTest
import kotlinx.coroutines.test.setMain
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Test

@OptIn(ExperimentalCoroutinesApi::class)
class LauncherViewModelLayoutTest {
  private val dispatcher = StandardTestDispatcher()
  private val initialOrder = listOf(WidgetId.WEATHER, WidgetId.PHOTO_GALLERY, WidgetId.MINI_CLOCK)

  @Before fun setUpMain() = Dispatchers.setMain(dispatcher)
  @After fun resetMain() = Dispatchers.resetMain()

  private class FakePreferences : LauncherPreferencesStore {
    override suspend fun read() = LauncherPreferences()
    override suspend fun setWallpaper(id: WallpaperId) = Unit
    override suspend fun setEnabledWidgets(ids: List<WidgetId>) = Unit
  }

  private object FixedClock : LauncherClock {
    override val ticks: Flow<Long> = emptyFlow()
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

  private class FakeRepository(
    initialOrder: List<WidgetId>,
    canReorder: Boolean = true,
    private val writeHandler: suspend (List<WidgetId>, Long?, Int) -> LayoutWriteResult,
  ) : LauncherRepository {
    val layout = MutableStateFlow<AsyncValue<WidgetLayout>>(
      AsyncValue.Success(WidgetLayout(initialOrder, 0L), "qa", 0L),
    )
    val capabilities = MutableStateFlow(WidgetLayoutCapabilities(canReorder = canReorder))
    val writes = mutableListOf<Pair<List<WidgetId>, Long?>>()

    override fun observeSnapshot(): Flow<LauncherSnapshot> = emptyFlow()
    override fun observeWidgetLayout(): Flow<AsyncValue<WidgetLayout>> = layout
    override fun layoutCapabilities(): Flow<WidgetLayoutCapabilities> = capabilities

    override suspend fun replaceWidgetLayout(
      orderedIds: List<WidgetId>,
      expectedRevision: Long?,
    ): LayoutWriteResult {
      writes += orderedIds to expectedRevision
      val result = writeHandler(orderedIds, expectedRevision, writes.size)
      if (result is LayoutWriteResult.Success) {
        layout.value = AsyncValue.Success(
          WidgetLayout(orderedIds, result.newRevision),
          "qa",
          writes.size.toLong(),
        )
      }
      return result
    }

    override suspend fun launchApp(id: String): ActionResult = ActionResult.Success
    override suspend fun openMedia(item: MediaItem): ActionResult = ActionResult.Success
    override suspend fun selectInput(id: String): ActionResult = ActionResult.Success
  }

  private data class Fixture(
    val viewModel: LauncherViewModel,
    val store: ViewModelStore,
  )

  private fun viewModel(repository: FakeRepository): Fixture {
    val store = ViewModelStore()
    val factory = LauncherViewModelFactory(FakePreferences(), FixedClock, repository = repository)
    return Fixture(ViewModelProvider(store, factory)[LauncherViewModel::class.java], store)
  }

  private fun LauncherViewModel.openAndPickUp(id: WidgetId) {
    onAction(LauncherAction.OpenWidgetPanel)
    onAction(LauncherAction.RequestPanelFocus(FocusId.WidgetChoice(id)))
    onAction(LauncherAction.BeginWidgetMove(id, WidgetMoveTrigger.DPAD_RIGHT))
  }

  @Test
  fun `drop_keeps_draft_then_saved_acknowledges_revision_and_persisted_order`() = runTest(dispatcher) {
    val repository = FakeRepository(initialOrder) { _, _, _ -> LayoutWriteResult.Success(1L) }
    val fixture = viewModel(repository)
    runCurrent()
    try {
      val vm = fixture.viewModel
      assertTrue(vm.uiState.value.isReady)
      vm.openAndPickUp(WidgetId.PHOTO_GALLERY)
      vm.onAction(LauncherAction.MoveWidget(1))
      val draft = listOf(WidgetId.WEATHER, WidgetId.MINI_CLOCK, WidgetId.PHOTO_GALLERY)
      assertEquals(draft, vm.uiState.value.enabledWidgetIds)
      assertEquals(LayoutSaveStatus.SAVING, vm.uiState.value.widgetLayoutSave.status)

      vm.onAction(LauncherAction.DropWidget)
      runCurrent()

      assertNull(vm.uiState.value.widgetMove)
      assertEquals(draft, vm.uiState.value.enabledWidgetIds)
      assertEquals(draft, vm.uiState.value.persistedWidgetIds)
      assertEquals(LayoutSaveStatus.SAVED, vm.uiState.value.widgetLayoutSave.status)
      assertEquals(1L, vm.uiState.value.widgetLayoutRevision)
      assertEquals(listOf(draft), repository.writes.map { it.first })
    } finally {
      fixture.store.clear()
    }
  }

  @Test
  fun `cancel_after_in_flight_draft_restores_original_and_lands_newest_generation`() = runTest(dispatcher) {
    val firstStarted = CompletableDeferred<Unit>()
    val releaseFirst = CompletableDeferred<Unit>()
    val releaseSecond = CompletableDeferred<Unit>()
    val repository = FakeRepository(initialOrder) { _, _, call ->
      if (call == 1) {
        firstStarted.complete(Unit)
        releaseFirst.await()
      } else {
        releaseSecond.await()
      }
      LayoutWriteResult.Success(call.toLong())
    }
    val fixture = viewModel(repository)
    runCurrent()
    try {
      val vm = fixture.viewModel
      vm.openAndPickUp(WidgetId.PHOTO_GALLERY)
      vm.onAction(LauncherAction.MoveWidget(1))
      runCurrent()
      advanceTimeBy(225L)
      runCurrent()
      firstStarted.await()
      val draft = repository.writes.single().first

      vm.onAction(LauncherAction.CancelWidgetMove)
      runCurrent()
      assertEquals(initialOrder, vm.uiState.value.enabledWidgetIds)
      assertNull(vm.uiState.value.widgetMove)
      assertEquals(LayoutSaveStatus.SAVING, vm.uiState.value.widgetLayoutSave.status)

      releaseFirst.complete(Unit)
      runCurrent()
      assertEquals("Cancel write must wait for the old transaction", 2, repository.writes.size)
      assertEquals(initialOrder, vm.uiState.value.enabledWidgetIds)
      assertEquals("An older completion cannot replace active restored draft", initialOrder, vm.uiState.value.enabledWidgetIds)
      assertEquals(LayoutSaveStatus.SAVING, vm.uiState.value.widgetLayoutSave.status)

      releaseSecond.complete(Unit)
      runCurrent()
      assertEquals(listOf(draft, initialOrder), repository.writes.map { it.first })
      assertEquals(listOf(0L, 1L), repository.writes.map { it.second })
      assertEquals(initialOrder, vm.uiState.value.persistedWidgetIds)
      assertEquals(LayoutSaveStatus.SAVED, vm.uiState.value.widgetLayoutSave.status)
      assertEquals(2L, vm.uiState.value.widgetLayoutRevision)
    } finally {
      fixture.store.clear()
    }
  }

  @Test
  fun `newest_failure_retains_draft_and_retry_persists_same_intent`() = runTest(dispatcher) {
    val repository = FakeRepository(initialOrder) { _, _, call ->
      if (call == 1) {
        LayoutWriteResult.Failure(ProviderError(ProviderErrorReason.UNAVAILABLE, "QA read-only"))
      } else {
        LayoutWriteResult.Success(1L)
      }
    }
    val fixture = viewModel(repository)
    runCurrent()
    try {
      val vm = fixture.viewModel
      vm.openAndPickUp(WidgetId.PHOTO_GALLERY)
      vm.onAction(LauncherAction.MoveWidget(1))
      val draft = vm.uiState.value.enabledWidgetIds
      vm.onAction(LauncherAction.DropWidget)
      runCurrent()

      assertEquals(draft, vm.uiState.value.enabledWidgetIds)
      assertEquals(initialOrder, vm.uiState.value.persistedWidgetIds)
      assertEquals(LayoutSaveStatus.ERROR, vm.uiState.value.widgetLayoutSave.status)
      assertEquals(ProviderErrorReason.UNAVAILABLE, vm.uiState.value.widgetLayoutSave.error?.reason)

      vm.onAction(LauncherAction.RetryWidgetLayoutSave)
      runCurrent()
      assertEquals(listOf(draft, draft), repository.writes.map { it.first })
      assertEquals(draft, vm.uiState.value.persistedWidgetIds)
      assertEquals(LayoutSaveStatus.SAVED, vm.uiState.value.widgetLayoutSave.status)
    } finally {
      fixture.store.clear()
    }
  }

  @Test
  fun `capability_off_blocks_pickup_and_configuration_writes`() = runTest(dispatcher) {
    val repository = FakeRepository(initialOrder, canReorder = false) { _, _, _ -> LayoutWriteResult.Success(1L) }
    val fixture = viewModel(repository)
    runCurrent()
    try {
      val vm = fixture.viewModel
      assertFalse(vm.uiState.value.widgetLayoutCapabilities.canReorder)
      vm.openAndPickUp(WidgetId.PHOTO_GALLERY)
      assertNull(vm.uiState.value.widgetMove)
      vm.onAction(LauncherAction.MoveWidget(1))
      vm.onAction(LauncherAction.DropWidget)
      vm.onAction(LauncherAction.ToggleWidget(WidgetId.GROK))
      runCurrent()

      assertEquals(initialOrder, vm.uiState.value.enabledWidgetIds)
      assertTrue(repository.writes.isEmpty())
    } finally {
      fixture.store.clear()
    }
  }
}
