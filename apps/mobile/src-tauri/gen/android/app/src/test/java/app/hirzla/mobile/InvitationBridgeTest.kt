package app.hirzla.mobile

import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Before
import org.junit.Test

/** What `InvitationBridge` keeps of a link sent by another application (ADR 0098 § 2). */
class InvitationBridgeTest {
  private val link = "hirzla-invitation:AZaz09-_"

  @Before
  fun empty() {
    InvitationBridge.take()
  }

  @Test
  fun aLinkIsGivenOnce() {
    InvitationBridge.offer(link)
    assertEquals(link, InvitationBridge.take())
    assertNull(InvitationBridge.take())
  }

  @Test
  fun aNewerLinkReplacesTheEarlierOne() {
    InvitationBridge.offer(link)
    InvitationBridge.offer(link + "B")
    assertEquals(link + "B", InvitationBridge.take())
    assertNull(InvitationBridge.take())
  }

  @Test
  fun anythingElseIsDropped() {
    val bad = listOf(
      null,
      "",
      "hirzla-invitation:",
      "hirzla-demande:AAAA",
      "HIRZLA-INVITATION:AAAA",
      "https://example.com/",
      " $link",
      "$link ",
      "$link\n",
      "$link=",
      "$link+/",
      "$link%41",
      "$link?x",
      link + "\u00e9",
    )
    for (text in bad) {
      InvitationBridge.offer(text)
      assertNull(text, InvitationBridge.take())
    }
  }

  @Test
  fun theLengthIsBounded() {
    val prefix = "hirzla-invitation:"
    val longest = prefix + "A".repeat(128 * 1024 - prefix.length)
    InvitationBridge.offer(longest)
    assertEquals(longest, InvitationBridge.take())
    InvitationBridge.offer(longest + "A")
    assertNull(InvitationBridge.take())
  }

  @Test
  fun aRefusedLinkLeavesTheEarlierOne() {
    InvitationBridge.offer(link)
    InvitationBridge.offer("hirzla-demande:AAAA")
    assertEquals(link, InvitationBridge.take())
  }
}
