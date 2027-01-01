package com.speedtv.launcher.runtime.data

import com.speedtv.launcher.runtime.domain.ActionResult
import com.speedtv.launcher.runtime.domain.AsyncValue
import com.speedtv.launcher.runtime.domain.LauncherRepository
import com.speedtv.launcher.runtime.domain.LauncherSnapshot
import com.speedtv.launcher.runtime.domain.LayoutWriteResult
import com.speedtv.launcher.runtime.domain.ProviderDescriptor
import com.speedtv.launcher.runtime.domain.ProviderError
import com.speedtv.launcher.runtime.domain.ProviderErrorReason
import com.speedtv.launcher.runtime.domain.ProviderRegistry
import com.speedtv.launcher.runtime.domain.RuntimeFeatureFlags
import com.speedtv.launcher.runtime.domain.RuntimeProvider
import com.speedtv.launcher.runtime.domain.SourceMode
import com.speedtv.launcher.runtime.domain.WidgetLayout
import com.speedtv.launcher.runtime.domain.WidgetLayoutCapabilities
import com.speedtv.launcher.runtime.domain.WidgetLayoutProvider
import com.speedtv.launcher.runtime.domain.model.InputSource
import com.speedtv.launcher.runtime.domain.model.LauncherApp
import com.speedtv.launcher.runtime.domain.model.MediaItem
import com.speedtv.launcher.runtime.domain.model.WatchNextType
import com.speedtv.launcher.runtime.domain.model.WidgetId
import com.speedtv.launcher.runtime.domain.providers.AppCatalog
import com.speedtv.launcher.runtime.domain.providers.AppLauncher
import com.speedtv.launcher.runtime.domain.providers.ContentProvider
import com.speedtv.launcher.runtime.domain.providers.InputProvider
import com.speedtv.launcher.runtime.domain.providers.MediaLauncher
import com.speedtv.launcher.runtime.domain.providers.MediaSessionProvider
import com.speedtv.launcher.runtime.domain.providers.NowPlaying
import com.speedtv.launcher.runtime.domain.providers.RecommendationProvider
import com.speedtv.launcher.runtime.domain.toProviderError
import java.util.Locale
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.TimeoutCancellationException
import kotlinx.coroutines.channels.Channel
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.channelFlow
import kotlinx.coroutines.flow.combine
import kotlinx.coroutines.flow.flowOf
import kotlinx.coroutines.flow.map
import kotlinx.coroutines.launch
import kotlinx.coroutines.withTimeoutOrNull

class AggregatingLauncherRepository(
  private val registry: ProviderRegistry,
  private val layoutProvider: WidgetLayoutProvider,
  private val flags: RuntimeFeatureFlags = RuntimeFeatureFlags(),
  private val appLauncher: AppLauncher? = null,
  private val mediaLauncher: MediaLauncher? = null,
  private val cache: RuntimeCache = RuntimeCache(),
  private val timeSource: () -> Long = System::currentTimeMillis,
) : LauncherRepository {
  override fun observeSnapshot(): Flow<LauncherSnapshot> {
    val apps = aggregate<AppCatalog, LauncherApp>(
      section = "apps",
      observe = { it.observeApps() },
      id = { it.id },
      rank = { items ->
        if (items.all { it.isMock }) {
          items
        } else {
          items.sortedWith(
            compareBy<RankedItem<LauncherApp>> { it.value.name.lowercase(Locale.ROOT) }.thenBy { it.value.id },
          )
        }
      },
    )
    val inputs = aggregate<InputProvider, InputSource>(
      section = "inputs",
      observe = { it.observeInputs() },
      id = { it.id },
    )
    val watching = aggregate<ContentProvider, MediaItem>(
      section = "continue-watching",
      observe = { it.observeContinueWatching() },
      id = { it.id },
      rank = { items -> rankWatchNext(items) },
    )
    val recommendations = aggregate<RecommendationProvider, MediaItem>(
      section = "recommendations",
      observe = { it.observeRecommendations() },
      id = { it.id },
      rank = { items -> rankRecommendations(items) },
    )
    val nowPlayingFlow: Flow<AsyncValue<NowPlaying?>> = registry.providers(MediaSessionProvider::class)
      .firstOrNull()
      ?.observeNowPlaying()
      ?: flowOf(AsyncValue.Success(null, "none", timeSource()))
    return combine(apps, inputs, watching, recommendations, nowPlayingFlow) {
        appValue, inputValue, watchingValue, recommendationValue, nowPlayingValue ->
      LauncherSnapshot(appValue, inputValue, watchingValue, recommendationValue, nowPlayingValue)
    }
  }

  override fun observeWidgetLayout(): Flow<AsyncValue<WidgetLayout>> = layoutProvider.observeLayout()
  override fun layoutCapabilities(): Flow<WidgetLayoutCapabilities> = layoutProvider.capabilities()

  override suspend fun replaceWidgetLayout(
    orderedIds: List<WidgetId>,
    expectedRevision: Long?,
  ): LayoutWriteResult = layoutProvider.replaceLayout(orderedIds, expectedRevision)

  override suspend fun launchApp(id: String): ActionResult = runAction {
    appLauncher?.launch(id) ?: unavailableAction("No app launcher is registered")
  }

  override suspend fun openMedia(item: MediaItem): ActionResult = runAction {
    mediaLauncher?.open(item) ?: unavailableAction("No media launcher is registered")
  }

  override suspend fun selectInput(id: String): ActionResult = runAction {
    eligibleProviders(registry.providers(InputProvider::class)).firstOrNull()?.selectInput(id)
      ?: unavailableAction("No input provider is registered")
  }

  private inline fun runAction(action: () -> ActionResult): ActionResult = try {
    action()
  } catch (cancellation: CancellationException) {
    throw cancellation
  } catch (error: Exception) {
    ActionResult.Failure(error.toProviderError())
  }

  private inline fun <reified P : RuntimeProvider, T> aggregate(
    section: String,
    noinline observe: (P) -> Flow<AsyncValue<List<T>>>,
    noinline id: (T) -> String,
    noinline rank: (List<RankedItem<T>>) -> List<RankedItem<T>> = { it },
  ): Flow<AsyncValue<List<T>>> {
    val providers = eligibleProviders(registry.providers(P::class))
    if (providers.isEmpty()) {
      return flowOf(AsyncValue.Success(emptyList(), EMPTY_SOURCE_ID, timeSource()))
    }
    val flows = providers.map { provider ->
      cachedProvider(provider.descriptor, section) { observe(provider) }
        .map { value -> ProviderValue(provider.descriptor, value) }
    }
    return combine(flows) { values ->
      mergeSection(values.toList(), flags.sourceMode, id, rank)
    }
  }

  private fun <T> cachedProvider(
    descriptor: ProviderDescriptor,
    section: String,
    source: () -> Flow<AsyncValue<List<T>>>,
  ): Flow<AsyncValue<List<T>>> {
    val key = "${descriptor.id}/$section"
    return channelFlow {
      val initialCache = cache.stale<List<T>>(key)
      initialCache?.let { send(it) }
      val upstreamValues = Channel<AsyncValue<List<T>>>(Channel.UNLIMITED)
      val upstream = launch {
        try {
          source().collect { upstreamValues.send(it) }
        } catch (error: Exception) {
          if (error is CancellationException && error !is TimeoutCancellationException) throw error
          upstreamValues.send(AsyncValue.Failure(error.toProviderError()))
        } finally {
          upstreamValues.close()
        }
      }

      var terminalResultSeen = false
      var previous = initialCache?.value
      try {
        while (true) {
          val received = if (terminalResultSeen) {
            upstreamValues.receiveCatching()
          } else {
            withTimeoutOrNull(flags.providerQueryTimeoutMs) { upstreamValues.receiveCatching() }
          }
          if (received == null) {
            val cached = cache.stale<List<T>>(key)
            if (cached != null) {
              send(cached)
            } else {
              send(AsyncValue.Failure(ProviderError(ProviderErrorReason.TIMEOUT, "Provider's first result timed out"), previous))
            }
            break
          }
          val current = received.getOrNull()
          if (current == null) {
            if (!terminalResultSeen) {
              val cached = cache.stale<List<T>>(key)
              if (cached != null) {
                send(cached)
              } else {
                send(AsyncValue.Failure(ProviderError(ProviderErrorReason.UNAVAILABLE, "Provider completed without a result"), previous))
              }
            }
            break
          }
          when (current) {
            is AsyncValue.Success -> {
              terminalResultSeen = true
              previous = current.value
              cache.put(key, current)
              send(current)
            }
            is AsyncValue.Failure -> {
              terminalResultSeen = true
              previous = current.previous ?: previous
              val cached = cache.stale<List<T>>(key)
              when {
                cached != null -> send(cached)
                current.previous != null -> {
                  val stale = AsyncValue.Success(current.previous, descriptor.id, timeSource(), isStale = true)
                  cache.put(key, stale)
                  send(stale)
                }
                else -> send(AsyncValue.Failure(current.error, previous))
              }
            }
            is AsyncValue.Loading -> {
              previous = current.previous ?: previous
              send(cache.stale<List<T>>(key) ?: AsyncValue.Loading(previous))
            }
            AsyncValue.NotLoaded -> send(cache.stale<List<T>>(key) ?: AsyncValue.NotLoaded)
          }
        }
      } finally {
        upstream.cancel()
      }
    }
  }

  private fun <T> mergeSection(
    values: List<ProviderValue<T>>,
    sourceMode: SourceMode,
    id: (T) -> String,
    rank: (List<RankedItem<T>>) -> List<RankedItem<T>>,
  ): AsyncValue<List<T>> {
    val system = values.filterNot { it.descriptor.isMock }
    val mocks = values.filter { it.descriptor.isMock }
    if (sourceMode != SourceMode.SYSTEM_WITH_MOCK_FALLBACK) {
      return mergeResolved(values, id, rank)
    }

    // A real source that answered wins, including an empty answer: "nothing to watch yet" is the
    // truth and must not be dressed up as sample content. Only when every real source failed does
    // a complete mock section stand in, and mock cards are never mixed into real ones.
    val hasRealAnswer = system.any { it.value is AsyncValue.Success }
    if (hasRealAnswer) return mergeResolved(system, id, rank)

    // Do not flash mock content while at least one real source is still resolving.
    val waitingForRealSource = system.any { it.value is AsyncValue.Loading || it.value is AsyncValue.NotLoaded }
    if (waitingForRealSource) return mergeResolved(system, id, rank)

    return if (mocks.isNotEmpty()) mergeResolved(mocks, id, rank) else mergeResolved(system, id, rank)
  }

  private fun <T> mergeResolved(
    values: List<ProviderValue<T>>,
    id: (T) -> String,
    rank: (List<RankedItem<T>>) -> List<RankedItem<T>>,
  ): AsyncValue<List<T>> {
    val successes = values.mapNotNull { provider ->
      (provider.value as? AsyncValue.Success)?.let { provider.descriptor to it }
    }
    if (successes.isNotEmpty()) {
      val ranked = rankedItems(successes, id)
      return AsyncValue.Success(
        value = rank(ranked).map { it.value },
        sourceId = successes.joinToString("+") { it.first.id },
        updatedAtMs = successes.maxOf { it.second.updatedAtMs },
        isStale = successes.any { it.second.isStale },
      )
    }

    val previous = previousValues(values, id)
    if (values.any { it.value is AsyncValue.Loading || it.value is AsyncValue.NotLoaded }) {
      return AsyncValue.Loading(previous)
    }
    val failure = values.firstNotNullOfOrNull { (it.value as? AsyncValue.Failure)?.error }
    return if (failure != null) {
      AsyncValue.Failure(failure, previous)
    } else {
      AsyncValue.Success(emptyList(), EMPTY_SOURCE_ID, timeSource())
    }
  }

  private fun <T> rankedItems(
    successes: List<Pair<ProviderDescriptor, AsyncValue.Success<List<T>>>>,
    id: (T) -> String,
  ): List<RankedItem<T>> {
    val seen = mutableSetOf<String>()
    val result = mutableListOf<RankedItem<T>>()
    successes.forEach { (descriptor, success) ->
      success.value.forEachIndexed { index, item ->
        if (seen.add(id(item))) {
          result += RankedItem(descriptor.id, descriptor.priority, index, descriptor.isMock, item)
        }
      }
    }
    return result
  }

  private fun <T> previousValues(values: List<ProviderValue<T>>, id: (T) -> String): List<T>? {
    var found = false
    val seen = mutableSetOf<String>()
    val result = mutableListOf<T>()
    values.forEach { provider ->
      val previous = when (val value = provider.value) {
        is AsyncValue.Loading -> value.previous
        is AsyncValue.Failure -> value.previous
        else -> null
      }
      previous?.forEach { item ->
        found = true
        if (seen.add(id(item))) result += item
      }
    }
    return result.takeIf { found }
  }

  private fun <T : RuntimeProvider> eligibleProviders(providers: List<T>): List<T> {
    val mocks = providers.filter { it.descriptor.isMock }
    val system = providers.filterNot { it.descriptor.isMock }
    return when (flags.sourceMode) {
      SourceMode.MOCK_ONLY -> mocks.ifEmpty { providers }
      SourceMode.SYSTEM_ONLY -> system
      SourceMode.SYSTEM_WITH_MOCK_FALLBACK -> providers
    }
  }

  private data class ProviderValue<T>(
    val descriptor: ProviderDescriptor,
    val value: AsyncValue<List<T>>,
  )

  private data class RankedItem<T>(
    val providerId: String,
    val priority: Int,
    val index: Int,
    val isMock: Boolean,
    val value: T,
  )

  private companion object {
    const val EMPTY_SOURCE_ID = "none"

    fun unavailableAction(message: String) = ActionResult.Failure(
      ProviderError(ProviderErrorReason.UNAVAILABLE, message),
    )

    fun rankWatchNext(items: List<RankedItem<MediaItem>>): List<RankedItem<MediaItem>> {
      if (items.all { it.isMock }) return items
      return items.sortedWith(
        compareBy<RankedItem<MediaItem>> {
          when (it.value.watchNextType) {
            WatchNextType.CONTINUE -> 0
            WatchNextType.NEXT -> 1
            WatchNextType.NEW -> 2
            WatchNextType.WATCHLIST -> 3
            null -> 4
          }
        }
          .thenByDescending { it.value.lastEngagementTimeMs ?: Long.MIN_VALUE }
          .thenBy { it.providerId }
          .thenBy { it.value.id },
      )
    }

    fun rankRecommendations(items: List<RankedItem<MediaItem>>): List<RankedItem<MediaItem>> {
      if (items.all { it.isMock }) return items
      return items.sortedWith(
        // Real preview clips (HLS previewVideoUri) lead; poster-only cards follow.
        compareBy<RankedItem<MediaItem>> { if (it.value.previewVideoUri.isNullOrBlank()) 1 else 0 }
          .thenBy { it.priority }
          .thenBy { it.value.channelId ?: Long.MAX_VALUE }
          .thenBy { it.value.programWeight ?: Int.MAX_VALUE }
          .thenBy { it.value.id },
      )
    }
  }
}
