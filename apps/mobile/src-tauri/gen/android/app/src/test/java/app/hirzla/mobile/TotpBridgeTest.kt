package app.hirzla.mobile

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Test

/** What `TotpBridge` keeps of an address sent by another application (ADR 0106 § 2). */
class TotpBridgeTest {
  private val address = "otpauth://totp/Exemple:ada?secret=GEZDGNBVGY3TQOJQ&issuer=Exemple"

  @Before
  fun empty() {
    TotpBridge.take(0)
  }

  @Test
  fun anAddressIsGivenOnce() {
    assertTrue(TotpBridge.offer(address, 1000))
    assertEquals(address, TotpBridge.take(1001))
    assertNull(TotpBridge.take(1002))
  }

  @Test
  fun aNewerAddressReplacesTheEarlierOne() {
    TotpBridge.offer(address, 1000)
    TotpBridge.offer("$address&digits=8", 1001)
    assertEquals("$address&digits=8", TotpBridge.take(1002))
    assertNull(TotpBridge.take(1003))
  }

  @Test
  fun anAddressIsForgottenAfterTwoMinutes() {
    TotpBridge.offer(address, 1000)
    assertEquals(address, TotpBridge.take(1000 + TotpBridge.LIFETIME_MS - 1))
    TotpBridge.offer(address, 1000)
    assertNull(TotpBridge.take(1000 + TotpBridge.LIFETIME_MS))
    // Forgotten for good, not only hidden.
    TotpBridge.offer(address, 1000)
    TotpBridge.expire(1000 + TotpBridge.LIFETIME_MS)
    assertNull(TotpBridge.take(1001))
  }

  @Test
  fun theTimerOfAnEarlierAddressLeavesTheNewerOne() {
    TotpBridge.offer(address, 1000)
    TotpBridge.offer(address, 60_000)
    TotpBridge.expire(1000 + TotpBridge.LIFETIME_MS)
    assertEquals(address, TotpBridge.take(1000 + TotpBridge.LIFETIME_MS))
  }

  @Test
  fun anExportIsKeptToo() {
    val export = "otpauth-migration://offline?data=" + "A".repeat(5000)
    assertTrue(TotpBridge.offer(export, 1000))
    assertEquals(export, TotpBridge.take(1001))
  }

  @Test
  fun anythingElseIsDropped() {
    val bad = listOf(
      null,
      "",
      "otpauth://",
      "OTPAUTH://totp/x?secret=A",
      "otpauth-migration://",
      "otpauth-autre://offline?data=AAAA",
      "otpauth-migration://" + "A".repeat(16 * 1024),
      "hirzla-invitation:AAAA",
      "https://example.com/",
      " $address",
      "$address\n",
      "otpauth://" + "A".repeat(4096),
    )
    for (text in bad) {
      assertFalse(text, TotpBridge.offer(text, 1000))
      assertNull(text, TotpBridge.take(1000))
    }
  }
}
