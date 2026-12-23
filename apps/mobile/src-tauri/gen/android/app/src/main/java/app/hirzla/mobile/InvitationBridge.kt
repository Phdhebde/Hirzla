package app.hirzla.mobile

/**
 * The invitation link received from another application (ADR 0098 § 2), usually the camera
 * that read its QR code: `MainActivity` puts it here, the screens take it once through
 * `HirzlaPlugin`. Memory only, one link at most, never logged. The link holds no secret (ADR
 * 0046), but any application can send one: it only prefills a field.
 */
object InvitationBridge {
  private const val PREFIX = "hirzla-invitation:"

  /** The bound of `enrol_start` (apps/mobile/src-tauri/src/commands.rs). */
  private const val MAX_LENGTH = 128 * 1024

  private var link: String? = null

  /** Keeps `text` if it has the shape of a link, in place of an earlier one; drops it otherwise. */
  @Synchronized
  fun offer(text: String?) {
    if (text != null && wellFormed(text)) link = text
  }

  /** The link received, given once. */
  @Synchronized
  fun take(): String? {
    val taken = link
    link = null
    return taken
  }

  /** The prefix, then base64url only. The core alone decodes the link and judges it. */
  private fun wellFormed(text: String): Boolean =
    text.length in (PREFIX.length + 1)..MAX_LENGTH &&
      text.startsWith(PREFIX) &&
      (PREFIX.length until text.length).all { base64url(text[it]) }

  private fun base64url(c: Char): Boolean =
    c in 'A'..'Z' || c in 'a'..'z' || c in '0'..'9' || c == '-' || c == '_'
}
