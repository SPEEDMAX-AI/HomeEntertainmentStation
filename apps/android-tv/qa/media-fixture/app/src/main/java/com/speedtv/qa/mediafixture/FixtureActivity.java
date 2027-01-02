package com.speedtv.qa.mediafixture;

import android.app.Activity;
import android.content.Intent;
import android.graphics.Bitmap;
import android.graphics.Canvas;
import android.graphics.Color;
import android.graphics.Paint;
import android.net.Uri;
import android.os.Bundle;
import android.util.Log;
import android.view.Gravity;
import android.widget.TextView;
import androidx.tvprovider.media.tv.PreviewChannel;
import androidx.tvprovider.media.tv.PreviewChannelHelper;
import androidx.tvprovider.media.tv.PreviewProgram;
import androidx.tvprovider.media.tv.TvContractCompat;
import androidx.tvprovider.media.tv.WatchNextProgram;
import java.util.List;

/**
 * Separate normal-signed publisher used only by QA and demo runs.
 *
 * The provider rejects rows without a program {@code type} ("Missing the required column:
 * type") and the launcher's asset proxy only fetches http(s)/content artwork, so every row
 * gets an explicit program type plus a seeded poster URL. The poster host needs internet;
 * on an offline device the rows still publish and the UI renders them without artwork.
 */
public final class FixtureActivity extends Activity {
  public static final String ACTION_PLAY = "com.speedtv.qa.mediafixture.PLAY";
  /**
   * Target of the "QA Bad Package" recommendation. Nothing on a QA device installs this app, so
   * opening the row has to fail with INTENT_UNRESOLVED (G3) instead of starting anything.
   */
  static final String MISSING_PACKAGE = "com.netflix.ninja";
  private static final String TAG = "QaMediaFixture";
  private TextView status;

  private static final class WatchRow {
    final String key;
    final String title;
    final int watchNextType;
    final int programType;
    final long engagement;
    final int durationMs;
    final int positionMs;

    WatchRow(String key, String title, int watchNextType, int programType, long engagement,
        int durationMs, int positionMs) {
      this.key = key;
      this.title = title;
      this.watchNextType = watchNextType;
      this.programType = programType;
      this.engagement = engagement;
      this.durationMs = durationMs;
      this.positionMs = positionMs;
    }
  }

  private final WatchRow[] watchRows = new WatchRow[] {
    new WatchRow("qa-m2-continue-old", "QA Continue Old",
        TvContractCompat.WatchNextPrograms.WATCH_NEXT_TYPE_CONTINUE,
        TvContractCompat.PreviewProgramColumns.TYPE_MOVIE, 100L, 3_600_000, 900_000),
    new WatchRow("qa-m2-continue-new", "QA Continue New",
        TvContractCompat.WatchNextPrograms.WATCH_NEXT_TYPE_CONTINUE,
        TvContractCompat.PreviewProgramColumns.TYPE_TV_EPISODE, 200L, 2_700_000, 1_200_000),
    new WatchRow("qa-m2-next", "QA Next",
        TvContractCompat.WatchNextPrograms.WATCH_NEXT_TYPE_NEXT,
        TvContractCompat.PreviewProgramColumns.TYPE_TV_EPISODE, 1_000L, 2_400_000, 0),
    new WatchRow("qa-m2-new", "QA New",
        TvContractCompat.WatchNextPrograms.WATCH_NEXT_TYPE_NEW,
        TvContractCompat.PreviewProgramColumns.TYPE_MOVIE, 2_000L, 5_400_000, 0),
    new WatchRow("qa-m2-watchlist", "QA Watchlist",
        TvContractCompat.WatchNextPrograms.WATCH_NEXT_TYPE_WATCHLIST,
        TvContractCompat.PreviewProgramColumns.TYPE_MOVIE, 3_000L, 4_200_000, 0),
  };

  @Override
  protected void onCreate(Bundle savedInstanceState) {
    super.onCreate(savedInstanceState);
    status = new TextView(this);
    status.setTextColor(Color.WHITE);
    status.setBackgroundColor(Color.BLACK);
    status.setGravity(Gravity.CENTER);
    status.setTextSize(24);
    status.setPadding(48, 48, 48, 48);
    setContentView(status);

    if (ACTION_PLAY.equals(getIntent().getAction())) {
      String title = getIntent().getStringExtra("qa_title");
      status.setText("QA deep link opened\n" + (title == null ? "Fixture media" : title));
      Log.i(TAG, "QA fixture deep link opened");
      return;
    }
    status.setText("Publishing Speed TV QA media rows...");
    new Thread(this::publish, "qa-media-publisher").start();
  }

  private Intent deepLink(String title) {
    return new Intent(ACTION_PLAY)
      .setClassName(getPackageName(), FixtureActivity.class.getName())
      .putExtra("qa_title", title);
  }

  /**
   * Deep link aimed at an app that is not installed. No component and a private action, so no
   * activity on the device can match it.
   */
  private Intent missingAppLink() {
    return new Intent(MISSING_PACKAGE + ".action.PLAY").setPackage(MISSING_PACKAGE);
  }

  private Uri artworkFor(String key) {
    return Uri.parse("https://picsum.photos/seed/speedtv-" + key + "/640/360");
  }

  /**
   * PreviewChannelHelper refuses to publish a channel without a logo bitmap
   * ("Failed to add logo, so channel was not created"), so draw one locally instead of
   * depending on a resource or the network.
   */
  private Bitmap channelLogo() {
    Bitmap bitmap = Bitmap.createBitmap(128, 128, Bitmap.Config.ARGB_8888);
    Canvas canvas = new Canvas(bitmap);
    canvas.drawColor(Color.parseColor("#C8102E"));
    Paint paint = new Paint(Paint.ANTI_ALIAS_FLAG);
    paint.setColor(Color.WHITE);
    paint.setTextSize(52f);
    paint.setTextAlign(Paint.Align.CENTER);
    canvas.drawText("QA", 64f, 80f, paint);
    return bitmap;
  }

  private void publish() {
    PreviewChannelHelper helper = new PreviewChannelHelper(getApplicationContext());
    try {
      // Null selection intentionally asks the provider to remove only rows owned by this fixture UID.
      getContentResolver().delete(TvContractCompat.WatchNextPrograms.CONTENT_URI, null, null);
      for (WatchRow row : watchRows) {
        WatchNextProgram program = new WatchNextProgram.Builder()
          .setType(row.programType)
          .setWatchNextType(row.watchNextType)
          .setTitle(row.title)
          .setEpisodeTitle("Milestone 2 QA")
          .setDescription("Speed TV QA fixture row")
          .setPackageName(getPackageName())
          .setSearchable(true)
          .setBrowsable(true)
          .setIntent(deepLink(row.title))
          .setPosterArtUri(artworkFor(row.key))
          .setLastEngagementTimeUtcMillis(row.engagement)
          .setDurationMillis(row.durationMs)
          .setLastPlaybackPositionMillis(row.positionMs)
          .setInternalProviderId(row.key)
          .build();
        helper.publishWatchNextProgram(program);
      }

      try {
        List<PreviewChannel> existing = helper.getAllChannels();
        if (existing != null) {
          for (PreviewChannel channel : existing) {
            if (getPackageName().equals(channel.getPackageName())) {
              helper.deletePreviewChannel(channel.getId());
            }
          }
        }
      } catch (Exception cleanupError) {
        Log.w(TAG, "QA preview cleanup failed; publishing a fresh default channel", cleanupError);
      }

      PreviewChannel channel = new PreviewChannel.Builder()
        .setDisplayName("QA Recommended")
        .setDescription("Speed TV Milestone 2 controlled recommendations")
        .setInternalProviderId("qa-m2-preview-channel")
        .setLogo(channelLogo())
        .setAppLinkIntent(deepLink("QA Recommended"))
        .build();
      long channelId = helper.publishDefaultChannel(channel);
      for (int index = 1; index <= 5; index++) {
        String title = "QA Rec " + index;
        PreviewProgram program = new PreviewProgram.Builder()
          .setChannelId(channelId)
          .setType(index % 2 == 0
              ? TvContractCompat.PreviewProgramColumns.TYPE_TV_SERIES
              : TvContractCompat.PreviewProgramColumns.TYPE_MOVIE)
          .setWeight(index)
          .setTitle(title)
          .setEpisodeTitle("Milestone 2 QA")
          .setDescription("Speed TV QA recommendation row")
          .setPackageName(getPackageName())
          .setSearchable(true)
          .setBrowsable(true)
          .setIntent(deepLink(title))
          .setPosterArtUri(artworkFor("rec-" + index))
          .setInternalProviderId("qa-m2-rec-" + index)
          .build();
        helper.publishPreviewProgram(program);
      }
      // The G3 row: a recommendation whose launch names an app nobody installs. TvProvider stamps
      // package_name with the publishing package, so the missing app is named only inside the
      // intent URI; the launcher reports that as launch.package, so both the hub's open_intent
      // and its app-only fallback target com.netflix.ninja and fail with INTENT_UNRESOLVED.
      PreviewProgram missingApp = new PreviewProgram.Builder()
        .setChannelId(channelId)
        .setType(TvContractCompat.PreviewProgramColumns.TYPE_MOVIE)
        .setWeight(6)
        .setTitle("QA Bad Package")
        .setEpisodeTitle("Milestone 2 QA")
        .setDescription("Speed TV QA recommendation row for an app that is not installed")
        .setPackageName(getPackageName())
        .setSearchable(true)
        .setBrowsable(true)
        .setIntent(missingAppLink())
        .setPosterArtUri(artworkFor("rec-bad-package"))
        .setInternalProviderId("qa-m2-rec-bad-package")
        .build();
      helper.publishPreviewProgram(missingApp);
      Log.i(TAG, "QA_FIXTURE_READY package=" + getPackageName() + " watchNext=5 recommendations=6 missingApp=" + MISSING_PACKAGE + " channel=" + channelId);
      runOnUiThread(() -> status.setText("Speed TV QA Media Fixture\n5 Watch Next + 6 recommendations published"));
    } catch (Exception error) {
      Log.e(TAG, "QA_FIXTURE_PUBLISH_FAILED " + error.getClass().getSimpleName(), error);
      runOnUiThread(() -> status.setText("QA fixture publish failed\n" + error.getClass().getSimpleName()));
    }
  }
}
