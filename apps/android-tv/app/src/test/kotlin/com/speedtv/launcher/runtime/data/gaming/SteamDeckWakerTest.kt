package com.speedtv.launcher.runtime.data.gaming

import org.junit.Assert.assertArrayEquals
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertThrows
import org.junit.Assert.assertTrue
import org.junit.Test

class SteamDeckWakerTest {
  private val sampleMac = byteArrayOf(
    0xAA.toByte(), 0xBB.toByte(), 0xCC.toByte(), 0xDD.toByte(), 0xEE.toByte(), 0xFF.toByte(),
  )

  // --- parseMac / formatMac -------------------------------------------------------------------

  @Test
  fun `parseMac accepts colon dash and plain hex in either case`() {
    assertArrayEquals(sampleMac, SteamDeckWaker.parseMac("AA:BB:CC:DD:EE:FF"))
    assertArrayEquals(sampleMac, SteamDeckWaker.parseMac("aa:bb:cc:dd:ee:ff"))
    assertArrayEquals(sampleMac, SteamDeckWaker.parseMac("Aa:bB:Cc:dD:Ee:fF"))
    assertArrayEquals(sampleMac, SteamDeckWaker.parseMac("AA-BB-CC-DD-EE-FF"))
    assertArrayEquals(sampleMac, SteamDeckWaker.parseMac("aa-bb-cc-dd-ee-ff"))
    assertArrayEquals(sampleMac, SteamDeckWaker.parseMac("AABBCCDDEEFF"))
    assertArrayEquals(sampleMac, SteamDeckWaker.parseMac("aabbccddeeff"))
    assertArrayEquals(sampleMac, SteamDeckWaker.parseMac("  AA:BB:CC:DD:EE:FF  "))
  }

  @Test
  fun `parseMac rejects malformed addresses`() {
    val malformed = listOf(
      "",
      "   ",
      "AA:BB:CC:DD:EE",
      "AA:BB:CC:DD:EE:FF:00",
      "AA:BB:CC:DD:EE:FG",
      "GG:BB:CC:DD:EE:FF",
      "AABBCCDDEEF",
      "AABBCCDDEEFFF",
      "AABBCCDDEEFF00",
      "AA:BB-CC:DD:EE:FF",
      "AA BB CC DD EE FF",
      "AA.BB.CC.DD.EE.FF",
      "AA:BB:CC:DD:EE:F",
      "A:BB:CC:DD:EE:FF",
      "AA::BB:CC:DD:EE:FF",
      ":AA:BB:CC:DD:EE:FF",
      "AA:BB:CC:DD:EE:FF:",
      "AA-BB-CC-DD-EE-FF-",
      "AA:BB:CC:DD:EE:FF 00",
      "0xAA:BB:CC:DD:EE:FF",
      "AA:BB:CC:DD:EE:FF/24",
    )
    malformed.forEach { raw ->
      assertNull("Expected null for \"$raw\"", SteamDeckWaker.parseMac(raw))
    }
  }

  @Test
  fun `parseMac and formatMac round trip to canonical uppercase form`() {
    val parsed = SteamDeckWaker.parseMac("0a-1b-2c-3d-4e-5f")
    assertEquals("0A:1B:2C:3D:4E:5F", parsed?.let { SteamDeckWaker.formatMac(it) })
    assertEquals("AA:BB:CC:DD:EE:FF", SteamDeckWaker.formatMac(sampleMac))
  }

  @Test
  fun `formatMac pads single digit bytes as two uppercase hex digits`() {
    val bytes = byteArrayOf(0x00, 0x01, 0x0A, 0x10, 0x7F, 0xFF.toByte())
    assertEquals("00:01:0A:10:7F:FF", SteamDeckWaker.formatMac(bytes))
    assertNull(SteamDeckWaker.formatMac(ByteArray(5)))
    assertNull(SteamDeckWaker.formatMac(ByteArray(7)))
  }

  // --- buildMagicPacket -----------------------------------------------------------------------

  @Test
  fun `buildMagicPacket writes six ff bytes then sixteen copies of the mac`() {
    val packet = SteamDeckWaker.buildMagicPacket(sampleMac)

    assertEquals(102, packet.size)
    for (index in 0 until 6) {
      assertEquals(0xFF.toByte(), packet[index])
    }
    for (repeat in 0 until 16) {
      val offset = 6 + repeat * 6
      assertArrayEquals(sampleMac, packet.copyOfRange(offset, offset + 6))
    }
  }

  @Test
  fun `buildMagicPacket preserves leading zero and high bit bytes`() {
    val mac = byteArrayOf(0x00, 0x00, 0x00, 0x00, 0x00, 0x00)
    val packet = SteamDeckWaker.buildMagicPacket(mac)
    assertEquals(102, packet.size)
    assertEquals(0xFF.toByte(), packet[0])
    for (index in 6 until 102) assertEquals(0x00.toByte(), packet[index])
  }

  @Test
  fun `buildMagicPacket rejects macs that are not six bytes`() {
    assertThrows(IllegalArgumentException::class.java) { SteamDeckWaker.buildMagicPacket(ByteArray(0)) }
    assertThrows(IllegalArgumentException::class.java) { SteamDeckWaker.buildMagicPacket(ByteArray(5)) }
    assertThrows(IllegalArgumentException::class.java) { SteamDeckWaker.buildMagicPacket(ByteArray(7)) }
  }

  // --- isValidIpv4 ----------------------------------------------------------------------------

  @Test
  fun `isValidIpv4 accepts dotted quads with octets from zero to 255`() {
    val valid = listOf(
      "192.168.1.50",
      "0.0.0.0",
      "255.255.255.255",
      "10.0.0.1",
      "172.16.254.254",
      "1.2.3.4",
      " 192.168.1.50 ",
    )
    valid.forEach { ip -> assertTrue("Expected valid: \"$ip\"", SteamDeckWaker.isValidIpv4(ip)) }
  }

  @Test
  fun `isValidIpv4 rejects missing octets out of range values and junk`() {
    val invalid = listOf(
      "",
      "   ",
      "192.168.1",
      "192.168.1.1.1",
      "192.168.1.256",
      "256.0.0.1",
      "999.1.1.1",
      "192.168.1.-1",
      "192.168.1.+1",
      "192.168.01.1",
      "192.168.1.00",
      "192.168..1",
      ".192.168.1.1",
      "192.168.1.1.",
      "a.b.c.d",
      "192.168.1.1a",
      "192.168.1. 4",
      "1.2.3.4/24",
      "1.2.3.4:80",
      "0x7f.0.0.1",
    )
    invalid.forEach { ip -> assertFalse("Expected invalid: \"$ip\"", SteamDeckWaker.isValidIpv4(ip)) }
  }

  // --- broadcastAddress -----------------------------------------------------------------------

  @Test
  fun `broadcastAddress sets host bits for the prefix`() {
    assertEquals("192.168.1.255", SteamDeckWaker.broadcastAddress("192.168.1.50"))
    assertEquals("192.168.1.255", SteamDeckWaker.broadcastAddress("192.168.1.50", 24))
    assertEquals("192.168.255.255", SteamDeckWaker.broadcastAddress("192.168.1.50", 16))
    assertEquals("10.255.255.255", SteamDeckWaker.broadcastAddress("10.20.30.40", 8))
    assertEquals("172.31.255.255", SteamDeckWaker.broadcastAddress("172.16.5.9", 12))
    assertEquals("192.168.1.191", SteamDeckWaker.broadcastAddress("192.168.1.130", 26))
    assertEquals("192.168.1.63", SteamDeckWaker.broadcastAddress("192.168.1.1", 26))
  }

  @Test
  fun `broadcastAddress handles edge prefixes`() {
    assertEquals("192.168.1.50", SteamDeckWaker.broadcastAddress("192.168.1.50", 32))
    assertEquals("255.255.255.255", SteamDeckWaker.broadcastAddress("192.168.1.50", 0))
    assertEquals("255.255.255.255", SteamDeckWaker.broadcastAddress("0.0.0.0", 0))
    assertEquals("255.255.255.255", SteamDeckWaker.broadcastAddress("255.255.255.255", 24))
  }

  @Test
  fun `broadcastAddress returns null for invalid ip or prefix`() {
    assertNull(SteamDeckWaker.broadcastAddress("not-an-ip", 24))
    assertNull(SteamDeckWaker.broadcastAddress("192.168.1.256", 24))
    assertNull(SteamDeckWaker.broadcastAddress("", 24))
    assertNull(SteamDeckWaker.broadcastAddress("192.168.1.50", -1))
    assertNull(SteamDeckWaker.broadcastAddress("192.168.1.50", 33))
  }

  // --- subnetHostCandidates -------------------------------------------------------------------

  @Test
  fun `subnetHostCandidates lists all usable hosts of a 24 subnet except self`() {
    val candidates = SteamDeckWaker.subnetHostCandidates("192.168.1.50")
    assertEquals(253, candidates.size)
    assertEquals("192.168.1.1", candidates.first())
    assertEquals("192.168.1.254", candidates.last())
    assertFalse(candidates.contains("192.168.1.0"))
    assertFalse(candidates.contains("192.168.1.255"))
    assertFalse(candidates.contains("192.168.1.50"))
    assertEquals(candidates.size, candidates.distinct().size)
  }

  @Test
  fun `subnetHostCandidates can include self and respects the host cap`() {
    val withSelf = SteamDeckWaker.subnetHostCandidates("192.168.1.50", excludeSelf = false)
    assertEquals(254, withSelf.size)
    assertTrue(withSelf.contains("192.168.1.50"))

    val capped = SteamDeckWaker.subnetHostCandidates("10.0.0.7", excludeSelf = false, maxHosts = 10)
    assertEquals(10, capped.size)
    assertEquals("10.0.0.1", capped.first())
    assertEquals("10.0.0.10", capped.last())
  }

  @Test
  fun `subnetHostCandidates handles small prefixes and invalid input`() {
    assertEquals(
      listOf("192.168.1.5", "192.168.1.6"),
      SteamDeckWaker.subnetHostCandidates("192.168.1.5", prefixLength = 30, excludeSelf = false),
    )
    assertEquals(
      listOf("192.168.1.6"),
      SteamDeckWaker.subnetHostCandidates("192.168.1.5", prefixLength = 30, excludeSelf = true),
    )
    assertTrue(SteamDeckWaker.subnetHostCandidates("192.168.1.5", prefixLength = 31).isEmpty())
    assertTrue(SteamDeckWaker.subnetHostCandidates("192.168.1.5", prefixLength = 7).isEmpty())
    assertTrue(SteamDeckWaker.subnetHostCandidates("not-an-ip").isEmpty())
    assertTrue(SteamDeckWaker.subnetHostCandidates("192.168.1.5", maxHosts = 0).isEmpty())
  }

  // --- SteamDeckConfig derived state ----------------------------------------------------------

  @Test
  fun `config derives canonical values and configured flag`() {
    val config = SteamDeckWaker.SteamDeckConfig(
      mac = " aa-bb-cc-dd-ee-ff ",
      ip = " 192.168.1.50 ",
      hdmiInput = " hdmi2 ",
    )
    assertTrue(config.isConfigured)
    assertTrue(config.hasMac)
    assertFalse(config.missingMac)
    assertFalse(config.missingHdmi)
    assertEquals("AA:BB:CC:DD:EE:FF", config.macAddress)
    assertEquals("192.168.1.50", config.ipAddress)
    assertEquals("hdmi2", config.hdmiDestination)
  }

  @Test
  fun `config reports missing mac and hdmi independently`() {
    val missingMac = SteamDeckWaker.SteamDeckConfig(mac = "not-a-mac", ip = "", hdmiInput = "hdmi1")
    assertTrue(missingMac.missingMac)
    assertFalse(missingMac.missingHdmi)
    assertFalse(missingMac.isConfigured)
    assertNull(missingMac.macAddress)
    assertNull(missingMac.ipAddress)

    val missingHdmi = SteamDeckWaker.SteamDeckConfig(mac = "AA:BB:CC:DD:EE:FF", ip = "999.1.1.1", hdmiInput = "   ")
    assertFalse(missingHdmi.missingMac)
    assertTrue(missingHdmi.missingHdmi)
    assertFalse(missingHdmi.isConfigured)
    assertNull(missingHdmi.ipAddress)
    assertNull(missingHdmi.hdmiDestination)

    val empty = SteamDeckWaker.SteamDeckConfig()
    assertTrue(empty.missingMac)
    assertTrue(empty.missingHdmi)
    assertFalse(empty.isConfigured)
  }
}
