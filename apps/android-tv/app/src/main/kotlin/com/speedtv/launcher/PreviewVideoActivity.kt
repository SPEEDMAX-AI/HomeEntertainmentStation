package com.speedtv.launcher

import android.net.Uri
import android.os.Bundle
import android.view.Gravity
import android.view.ViewGroup
import android.widget.FrameLayout
import android.widget.MediaController
import android.widget.TextView
import android.widget.VideoView
import androidx.activity.ComponentActivity
import com.speedtv.launcher.ui.theme.Graphite
import androidx.compose.ui.graphics.toArgb

/** Lightweight full-screen player for TvProvider PreviewProgram preview-video URIs. */
class PreviewVideoActivity : ComponentActivity() {
  override fun onCreate(savedInstanceState: Bundle?) {
    super.onCreate(savedInstanceState)
    val uri = intent.getStringExtra(EXTRA_VIDEO_URI)
    if (uri.isNullOrBlank()) {
      finish()
      return
    }
    val root = FrameLayout(this).apply { setBackgroundColor(Graphite.toArgb()) }
    val video = VideoView(this)
    root.addView(video, FrameLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.MATCH_PARENT))
    val controller = MediaController(this)
    controller.setAnchorView(video)
    video.setMediaController(controller)
    video.setVideoURI(Uri.parse(uri))
    video.setOnErrorListener { _, _, _ ->
      val message = TextView(this).apply {
        text = "Preview is unavailable"
        textSize = 28f
        setTextColor(android.graphics.Color.WHITE)
        gravity = Gravity.CENTER
      }
      root.addView(message, FrameLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.MATCH_PARENT))
      true
    }
    video.setOnCompletionListener { finish() }
    setContentView(root)
    video.start()
  }

  companion object {
    const val EXTRA_VIDEO_URI = "preview_video_uri"
  }
}
