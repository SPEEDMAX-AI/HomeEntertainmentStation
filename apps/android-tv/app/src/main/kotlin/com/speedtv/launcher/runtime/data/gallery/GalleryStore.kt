package com.speedtv.launcher.runtime.data.gallery

import android.content.Context
import android.graphics.Bitmap
import android.graphics.BitmapFactory
import android.graphics.Matrix
import android.media.ExifInterface
import java.io.File
import java.io.FileOutputStream
import java.io.IOException
import java.io.InputStream
import java.util.Locale
import java.util.UUID
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext

/**
 * A photo stored by the Gallery module.
 *
 * [originalFile] keeps the exact bytes that were uploaded; [displayFile] is a JPEG copy
 * downsampled to at most [GalleryStore.MAX_DISPLAY_EDGE] pixels on its longest edge for
 * smooth TV rendering.
 */
data class GalleryPhoto(
  val id: String,
  val originalFile: File,
  val displayFile: File,
  val addedAtMs: Long,
  val name: String? = null,
  // Upright dimensions of the display copy (EXIF rotation applied); 0 when unknown.
  val displayWidth: Int = 0,
  val displayHeight: Int = 0,
)

/** Failure modes of [GalleryStore.savePhoto], mapped to HTTP statuses by the upload server. */
class GalleryException(message: String, val kind: Kind) : IOException(message) {
  enum class Kind { EMPTY, TOO_LARGE, NOT_AN_IMAGE, STORAGE }
}

/**
 * App-private Gallery storage rooted at `filesDir/gallery/`:
 *
 * ```
 * gallery/originals/<id>_<sanitized-name>   exact uploaded bytes
 * gallery/display/<id>.jpg                  downsampled JPEG (~quality 88, max edge 1920)
 * ```
 *
 * The id is the part of the original file name before the first `_`, so no database or
 * sidecar index is required; a corrupt or half-written file can never break the listing.
 * All public operations are safe to call from any dispatcher and switch to [Dispatchers.IO].
 */
class GalleryStore(
  context: Context,
  private val rootDir: File = File(context.applicationContext.filesDir, ROOT_DIR_NAME),
  private val maxUploadBytes: Long = MAX_UPLOAD_BYTES,
) {
  private val lock = Any()
  private val originalsDir = File(rootDir, ORIGINALS_DIR_NAME)
  private val displayDir = File(rootDir, DISPLAY_DIR_NAME)

  /** Lists saved photos, newest first. Missing display copies fall back to the original. */
  suspend fun listPhotos(): List<GalleryPhoto> = withContext(Dispatchers.IO) {
    synchronized(lock) {
      if (!originalsDir.isDirectory) return@synchronized emptyList<GalleryPhoto>()
      val now = System.currentTimeMillis()
      val files = originalsDir.listFiles().orEmpty()
      val photos = ArrayList<GalleryPhoto>(files.size)
      for (file in files) {
        val fileName = file.name
        if (!file.isFile) continue
        if (fileName.startsWith(TEMP_PREFIX)) {
          // A save was interrupted (process death / crash); clean stale temp files.
          if (now - file.lastModified() > STALE_TEMP_MS) runCatching { file.delete() }
          continue
        }
        val id = photoIdOf(fileName) ?: continue
        val display = File(displayDir, "$id.jpg").takeIf { it.isFile } ?: file
        val modified = file.lastModified()
        val bounds = BitmapFactory.Options().apply { inJustDecodeBounds = true }
        runCatching { BitmapFactory.decodeFile(display.absolutePath, bounds) }
        photos += GalleryPhoto(
          id = id,
          originalFile = file,
          displayFile = display,
          addedAtMs = if (modified > 0L) modified else 0L,
          name = photoNameOf(fileName),
          displayWidth = bounds.outWidth.coerceAtLeast(0),
          displayHeight = bounds.outHeight.coerceAtLeast(0),
        )
      }
      photos.sortWith(compareByDescending<GalleryPhoto> { it.addedAtMs }.thenByDescending { it.id })
      photos
    }
  }

  /**
   * Validates and stores an uploaded image.
   *
   * Rejects empty streams ([GalleryException.Kind.EMPTY]), streams larger than [maxUploadBytes]
   * ([GalleryException.Kind.TOO_LARGE]) and payloads that [BitmapFactory] cannot decode as an
   * image ([GalleryException.Kind.NOT_AN_IMAGE]). Nothing is left behind on disk on failure.
   */
  suspend fun savePhoto(inputStream: InputStream, originalFileName: String?): GalleryPhoto =
    withContext(Dispatchers.IO) {
      val safeName = sanitizeGalleryFileName(originalFileName)
      val tempFile = synchronized(lock) {
        ensureDirs()
        File(originalsDir, "$TEMP_PREFIX${UUID.randomUUID()}")
      }

      try {
        val byteCount = try {
          copyWithLimit(inputStream, tempFile, maxUploadBytes)
        } catch (e: GalleryException) {
          throw e
        } catch (e: IOException) {
          throw GalleryException("Could not read the uploaded photo", GalleryException.Kind.STORAGE)
        }
        if (byteCount <= 0L) {
          throw GalleryException("The uploaded file is empty", GalleryException.Kind.EMPTY)
        }

        // Bounds-only decode: cheap validation that never allocates pixels.
        val bounds = BitmapFactory.Options().apply { inJustDecodeBounds = true }
        try {
          BitmapFactory.decodeFile(tempFile.absolutePath, bounds)
        } catch (e: Throwable) {
          throw GalleryException("The uploaded file is not a readable image", GalleryException.Kind.NOT_AN_IMAGE)
        }
        if (bounds.outWidth <= 0 || bounds.outHeight <= 0) {
          throw GalleryException("The uploaded file is not a supported image", GalleryException.Kind.NOT_AN_IMAGE)
        }

        val displayBitmap = try {
          decodeDisplayBitmap(tempFile)
        } catch (e: OutOfMemoryError) {
          throw GalleryException("Not enough memory to process this photo", GalleryException.Kind.STORAGE)
        } catch (e: GalleryException) {
          throw e
        } catch (e: Throwable) {
          throw GalleryException("The uploaded image could not be decoded", GalleryException.Kind.NOT_AN_IMAGE)
        }

        try {
          synchronized(lock) {
            ensureDirs()
            val now = System.currentTimeMillis()
            val id = newPhotoId(now)
            val finalOriginal = File(originalsDir, "${id}_$safeName")
            val finalDisplay = File(displayDir, "$id.jpg")

            try {
              FileOutputStream(finalDisplay).use { out ->
                if (!displayBitmap.compress(Bitmap.CompressFormat.JPEG, DISPLAY_JPEG_QUALITY, out)) {
                  throw GalleryException("The display copy could not be encoded", GalleryException.Kind.STORAGE)
                }
                out.flush()
              }
              if (!tempFile.renameTo(finalOriginal)) {
                // Some file systems refuse renameTo; fall back to copying the original bytes.
                tempFile.copyTo(finalOriginal, overwrite = true)
                tempFile.delete()
              }
              finalOriginal.setLastModified(now)
              finalDisplay.setLastModified(now)
            } catch (e: GalleryException) {
              runCatching { finalDisplay.delete() }
              runCatching { finalOriginal.delete() }
              throw e
            } catch (e: IOException) {
              runCatching { finalDisplay.delete() }
              runCatching { finalOriginal.delete() }
              throw GalleryException("Could not save the photo to storage", GalleryException.Kind.STORAGE)
            }

            GalleryPhoto(
              id = id,
              originalFile = finalOriginal,
              displayFile = finalDisplay,
              addedAtMs = now,
              name = safeName,
              displayWidth = displayBitmap.width,
              displayHeight = displayBitmap.height,
            )
          }
        } finally {
          displayBitmap.recycle()
        }
      } finally {
        // After a successful rename the temp file no longer exists; this cleans failed attempts.
        runCatching { if (tempFile.exists()) tempFile.delete() }
      }
    }

  /** Deletes both the original and display copy for [id]. Returns true if anything was removed. */
  suspend fun deletePhoto(id: String): Boolean = withContext(Dispatchers.IO) {
    if (!isValidPhotoId(id)) return@withContext false
    synchronized(lock) {
      var removed = false
      val prefix = "${id}_"
      originalsDir.listFiles().orEmpty().forEach { file ->
        if (file.isFile && file.name.startsWith(prefix)) {
          if (file.delete()) removed = true
        }
      }
      val display = File(displayDir, "$id.jpg")
      if (display.isFile && display.delete()) removed = true
      removed
    }
  }

  private fun ensureDirs() {
    if (!originalsDir.isDirectory && !originalsDir.mkdirs() && !originalsDir.isDirectory) {
      throw GalleryException("Gallery storage is unavailable", GalleryException.Kind.STORAGE)
    }
    if (!displayDir.isDirectory && !displayDir.mkdirs() && !displayDir.isDirectory) {
      throw GalleryException("Gallery storage is unavailable", GalleryException.Kind.STORAGE)
    }
  }

  private fun newPhotoId(nowMs: Long): String {
    val originals = originalsDir.list().orEmpty()
    while (true) {
      val candidate = "${nowMs.toString(36)}-${UUID.randomUUID().toString().replace("-", "").take(12)}"
      if (originals.none { it.startsWith("${candidate}_") }) return candidate
    }
  }

  private fun copyWithLimit(input: InputStream, target: File, limit: Long): Long {
    var total = 0L
    val buffer = ByteArray(COPY_BUFFER_BYTES)
    FileOutputStream(target).use { out ->
      while (true) {
        val read = input.read(buffer)
        if (read < 0) break
        if (read == 0) continue
        total += read
        if (total > limit) {
          throw GalleryException(
            "Photo is too large (limit ${limit / (1024 * 1024)} MB)",
            GalleryException.Kind.TOO_LARGE,
          )
        }
        out.write(buffer, 0, read)
      }
      out.flush()
    }
    return total
  }

  companion object {
    const val ROOT_DIR_NAME = "gallery"
    const val ORIGINALS_DIR_NAME = "originals"
    const val DISPLAY_DIR_NAME = "display"
    const val MAX_DISPLAY_EDGE = 3840
    const val DISPLAY_JPEG_QUALITY = 93
    const val MAX_UPLOAD_BYTES = 25L * 1024 * 1024
    const val MAX_FILE_NAME_LENGTH = 80

    private const val DEFAULT_FILE_NAME = "photo.jpg"
    private const val MAX_EXTENSION_LENGTH = 10
    private const val TEMP_PREFIX = ".tmp-"
    private const val STALE_TEMP_MS = 60L * 60L * 1000L
    private const val COPY_BUFFER_BYTES = 64 * 1024
    private val PHOTO_ID_REGEX = Regex("^[a-z0-9-]{1,64}$")

    /**
     * Turns an arbitrary upload file name into a safe single path segment.
     *
     * Directory components are dropped, only letters/digits (any script), `.`, `-` and `_`
     * survive, other characters collapse into a single `_`, and leading/trailing
     * punctuation is trimmed. Long names are truncated while keeping a short extension.
     * Anything that sanitizes to nothing becomes `photo.jpg`.
     */
    fun sanitizeGalleryFileName(raw: String?): String {
      if (raw.isNullOrBlank()) return DEFAULT_FILE_NAME
      val base = raw.substringAfterLast('/').substringAfterLast('\\')
      val cleaned = buildString {
        var pendingUnderscore = false
        for (ch in base) {
          when {
            ch.isLetterOrDigit() || ch == '.' || ch == '-' || ch == '_' -> {
              if (pendingUnderscore && isNotEmpty() && last() != '_') append('_')
              pendingUnderscore = false
              // Collapse runs of underscores (both original and substituted) into one.
              if (ch == '_' && isNotEmpty() && last() == '_') continue
              append(ch)
            }
            else -> pendingUnderscore = isNotEmpty()
          }
        }
      }.trim('.', '_', '-')
      if (cleaned.isEmpty()) return DEFAULT_FILE_NAME
      if (cleaned.length <= MAX_FILE_NAME_LENGTH) return cleaned

      val dot = cleaned.lastIndexOf('.')
      val extension = if (
        dot in 1 until cleaned.length - 1 &&
        cleaned.length - dot - 1 <= MAX_EXTENSION_LENGTH &&
        cleaned.substring(dot + 1).all { it.isLetterOrDigit() }
      ) {
        cleaned.substring(dot)
      } else {
        ""
      }
      val basePart = (if (extension.isEmpty()) cleaned else cleaned.substring(0, dot))
        .take(MAX_FILE_NAME_LENGTH - extension.length)
        .trimEnd('.', '_', '-')
        .ifEmpty { "photo" }
      return basePart + extension
    }

    /**
     * Returns [desiredName] (sanitized) if it does not collide with [existingNames]
     * (case-insensitive), otherwise appends `-1`, `-2`, ... before the extension.
     */
    fun uniqueGalleryFileName(desiredName: String?, existingNames: Set<String>): String {
      val safe = sanitizeGalleryFileName(desiredName)
      val taken = HashSet<String>(existingNames.size * 2)
      existingNames.forEach { taken += it.lowercase(Locale.ROOT) }
      if (safe.lowercase(Locale.ROOT) !in taken) return safe
      val dot = safe.lastIndexOf('.')
      val hasExtension = dot in 1 until safe.length - 1
      val base = if (hasExtension) safe.substring(0, dot) else safe
      val extension = if (hasExtension) safe.substring(dot) else ""
      var index = 1
      while (true) {
        val candidate = "$base-$index$extension"
        if (candidate.lowercase(Locale.ROOT) !in taken) return candidate
        index++
      }
    }

    /**
     * Smallest power-of-two sample size such that neither edge of a [width] x [height] image
     * exceeds [maxEdge] after subsampling. Returns 1 for invalid/zero dimensions.
     */
    fun computeInSampleSize(width: Int, height: Int, maxEdge: Int): Int {
      if (width <= 0 || height <= 0 || maxEdge <= 0) return 1
      var sample = 1
      while (maxOf(width, height) / sample > maxEdge) {
        sample *= 2
      }
      return sample
    }

    internal fun isValidPhotoId(id: String): Boolean = PHOTO_ID_REGEX.matches(id)

    private fun photoIdOf(fileName: String): String? {
      val index = fileName.indexOf('_')
      if (index <= 0) return null
      val id = fileName.substring(0, index)
      return if (isValidPhotoId(id)) id else null
    }

    private fun photoNameOf(fileName: String): String? {
      val index = fileName.indexOf('_')
      if (index < 0 || index == fileName.length - 1) return null
      return fileName.substring(index + 1).takeIf { it.isNotBlank() }
    }
  }
}

/**
 * Decodes [file] subsampled to at most [GalleryStore.MAX_DISPLAY_EDGE] on its longest edge.
 * Caller owns the returned bitmap. Throws [GalleryException] when decoding fails.
 */
private fun decodeDisplayBitmap(file: File): Bitmap {
  val bounds = BitmapFactory.Options().apply { inJustDecodeBounds = true }
  BitmapFactory.decodeFile(file.absolutePath, bounds)
  val options = BitmapFactory.Options().apply {
    inSampleSize = GalleryStore.computeInSampleSize(
      bounds.outWidth,
      bounds.outHeight,
      GalleryStore.MAX_DISPLAY_EDGE,
    )
    inPreferredConfig = Bitmap.Config.ARGB_8888
  }
  val decoded = BitmapFactory.decodeFile(file.absolutePath, options)
    ?: throw GalleryException("The uploaded image could not be decoded", GalleryException.Kind.NOT_AN_IMAGE)
  val longest = maxOf(decoded.width, decoded.height)
  val scaled = if (longest <= GalleryStore.MAX_DISPLAY_EDGE) {
    decoded
  } else {
    // Defensive: decoders may round up by a pixel. Scale down so the contract always holds.
    val ratio = GalleryStore.MAX_DISPLAY_EDGE.toFloat() / longest.toFloat()
    val targetWidth = (decoded.width * ratio).toInt().coerceAtLeast(1)
    val targetHeight = (decoded.height * ratio).toInt().coerceAtLeast(1)
    try {
      val resized = Bitmap.createScaledBitmap(decoded, targetWidth, targetHeight, true)
      if (resized !== decoded) decoded.recycle()
      resized
    } catch (e: Throwable) {
      decoded.recycle()
      throw e
    }
  }
  return applyExifOrientation(file, scaled)
}

/** Applies camera EXIF rotation/flip so portrait phone photos are stored upright. */
private fun applyExifOrientation(file: File, bitmap: Bitmap): Bitmap {
  val orientation = runCatching {
    ExifInterface(file.absolutePath).getAttributeInt(
      ExifInterface.TAG_ORIENTATION,
      ExifInterface.ORIENTATION_NORMAL,
    )
  }.getOrDefault(ExifInterface.ORIENTATION_NORMAL)
  val matrix = Matrix()
  when (orientation) {
    ExifInterface.ORIENTATION_FLIP_HORIZONTAL -> matrix.setScale(-1f, 1f)
    ExifInterface.ORIENTATION_ROTATE_180 -> matrix.setRotate(180f)
    ExifInterface.ORIENTATION_FLIP_VERTICAL -> matrix.setScale(1f, -1f)
    ExifInterface.ORIENTATION_TRANSPOSE -> {
      matrix.setRotate(90f)
      matrix.postScale(-1f, 1f)
    }
    ExifInterface.ORIENTATION_ROTATE_90 -> matrix.setRotate(90f)
    ExifInterface.ORIENTATION_TRANSVERSE -> {
      matrix.setRotate(-90f)
      matrix.postScale(-1f, 1f)
    }
    ExifInterface.ORIENTATION_ROTATE_270 -> matrix.setRotate(-90f)
    else -> return bitmap
  }
  return try {
    val rotated = Bitmap.createBitmap(bitmap, 0, 0, bitmap.width, bitmap.height, matrix, true)
    if (rotated !== bitmap) bitmap.recycle()
    rotated
  } catch (e: Throwable) {
    bitmap
  }
}
