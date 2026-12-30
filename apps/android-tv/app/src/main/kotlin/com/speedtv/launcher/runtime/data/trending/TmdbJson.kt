package com.speedtv.launcher.runtime.data.trending

/**
 * Small, dependency-free JSON reader for TMDB payloads.
 *
 * The parsers deliberately do not use `org.json`: on Android that is a platform class, and
 * local JVM unit tests only see the stubbed `android.jar` version (every method throws
 * "not mocked") unless the Gradle test classpath adds a real implementation. Keeping the
 * reader in pure Kotlin lets the parsing tests run on the JVM with no dependency or build
 * changes while adding no third-party libraries to the APK.
 *
 * Supported grammar: RFC 8259 values (objects, arrays, strings with escapes including
 * surrogate-pair \uXXXX, numbers as Double, booleans, null) with a nesting depth cap.
 * Numbers are exposed as [Double]; callers convert with the helpers in TmdbParsing.kt.
 */
internal object TmdbJson {
  private const val MAX_DEPTH = 64

  /** Parses [text] as a JSON object, throwing [TrendingParseException] for anything else. */
  fun parseObject(text: String): Map<String, Any?> {
    val value = Parser(text).parseDocument()
    return value as? Map<String, Any?>
      ?: throw TrendingParseException("TMDB response was not a JSON object")
  }

  private class Parser(private val text: String) {
    private var pos = 0
    private var depth = 0

    fun parseDocument(): Any? {
      if (text.startsWith("\uFEFF")) pos = 1
      skipWhitespace()
      if (pos >= text.length) fail("Response was empty")
      val value = parseValue()
      skipWhitespace()
      if (pos != text.length) fail("Unexpected trailing content at $pos")
      return value
    }

    private fun parseValue(): Any? {
      if (pos >= text.length) fail("Unexpected end of input")
      return when (val c = text[pos]) {
        '{' -> parseObject()
        '[' -> parseArray()
        '"' -> parseString()
        't' -> parseLiteral("true", true)
        'f' -> parseLiteral("false", false)
        'n' -> parseLiteral("null", null)
        else -> if (c == '-' || c in '0'..'9') parseNumber() else fail("Unexpected character '$c' at $pos")
      }
    }

    private fun parseObject(): Map<String, Any?> {
      enter()
      pos++ // '{'
      val result = LinkedHashMap<String, Any?>()
      skipWhitespace()
      if (peek() == '}') {
        pos++
        depth--
        return result
      }
      while (true) {
        skipWhitespace()
        if (peek() != '"') fail("Expected a string key at $pos")
        val key = parseString()
        skipWhitespace()
        expect(':')
        skipWhitespace()
        result[key] = parseValue()
        skipWhitespace()
        when (peek()) {
          ',' -> pos++
          '}' -> {
            pos++
            depth--
            return result
          }
          else -> fail("Expected ',' or '}' at $pos")
        }
      }
    }

    private fun parseArray(): List<Any?> {
      enter()
      pos++ // '['
      val result = ArrayList<Any?>()
      skipWhitespace()
      if (peek() == ']') {
        pos++
        depth--
        return result
      }
      while (true) {
        skipWhitespace()
        result.add(parseValue())
        skipWhitespace()
        when (peek()) {
          ',' -> pos++
          ']' -> {
            pos++
            depth--
            return result
          }
          else -> fail("Expected ',' or ']' at $pos")
        }
      }
    }

    private fun parseString(): String {
      expect('"')
      val out = StringBuilder()
      while (true) {
        if (pos >= text.length) fail("Unterminated string")
        val c = text[pos++]
        when {
          c == '"' -> return out.toString()
          c == '\\' -> {
            if (pos >= text.length) fail("Unterminated escape sequence")
            when (val escape = text[pos++]) {
              '"' -> out.append('"')
              '\\' -> out.append('\\')
              '/' -> out.append('/')
              'b' -> out.append('\b')
              'f' -> out.append('\u000C')
              'n' -> out.append('\n')
              'r' -> out.append('\r')
              't' -> out.append('\t')
              'u' -> {
                if (pos + 4 > text.length) fail("Incomplete unicode escape")
                val hex = text.substring(pos, pos + 4)
                if (!hex.all { it in '0'..'9' || it in 'a'..'f' || it in 'A'..'F' }) {
                  fail("Invalid unicode escape '\\u$hex'")
                }
                out.append(hex.toInt(16).toChar())
                pos += 4
              }
              else -> fail("Unsupported escape '\\$escape'")
            }
          }
          c < ' ' -> fail("Unescaped control character in string")
          else -> out.append(c)
        }
      }
    }

    private fun parseNumber(): Double {
      val start = pos
      if (text[pos] == '-') pos++
      if (pos >= text.length) fail("Invalid number")
      when {
        text[pos] == '0' -> pos++
        text[pos] in '1'..'9' -> {
          pos++
          skipDigits()
        }
        else -> fail("Invalid number")
      }
      if (pos < text.length && text[pos] == '.') {
        pos++
        if (pos >= text.length || text[pos] !in '0'..'9') fail("Invalid number")
        skipDigits()
      }
      if (pos < text.length && (text[pos] == 'e' || text[pos] == 'E')) {
        pos++
        if (pos < text.length && (text[pos] == '+' || text[pos] == '-')) pos++
        if (pos >= text.length || text[pos] !in '0'..'9') fail("Invalid number")
        skipDigits()
      }
      val token = text.substring(start, pos)
      return token.toDoubleOrNull()?.takeIf { it.isFinite() } ?: fail("Invalid number '$token'")
    }

    private fun skipDigits() {
      while (pos < text.length && text[pos] in '0'..'9') pos++
    }

    private fun parseLiteral(literal: String, value: Any?): Any? {
      if (!text.startsWith(literal, pos)) fail("Unexpected token at $pos")
      pos += literal.length
      return value
    }

    private fun skipWhitespace() {
      while (pos < text.length) {
        val c = text[pos]
        if (c == ' ' || c == '\t' || c == '\n' || c == '\r') pos++ else break
      }
    }

    private fun peek(): Char? = if (pos < text.length) text[pos] else null

    private fun expect(expected: Char) {
      if (pos >= text.length || text[pos] != expected) fail("Expected '$expected' at $pos")
      pos++
    }

    private fun enter() {
      depth++
      if (depth > MAX_DEPTH) fail("JSON is nested too deeply")
    }

    private fun fail(message: String): Nothing = throw TrendingParseException(message)
  }
}
