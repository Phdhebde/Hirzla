package app.hirzla.mobile

/**
 * The `otpauth://` address the camera read from a QR code (ADR 0106 § 2): `TotpActivity` puts
 * it here, the application's Rust code takes it once through `HirzlaPlugin`. **It holds the key
 * of the code**: memory only, one address at most, never logged, never given to the web view,
 * forgotten after two minutes. A Java string cannot be wiped: a copy may stay in the memory of
 * the process until the collector reuses it (declared limit).
 *
 * Any application can send one: it is only a proposal, the user chooses where it goes.
 */
object TotpBridge {
  private const val PREFIX = "otpauth://"

  /** The bound of the core (docs/api-locale.md § 22.2), which counts bytes and judges again. */
  private const val MAX_LENGTH = 4096

  const val LIFETIME_MS = 120_000L

  private var address: String? = null
  private var since = 0L

  /**
   * Keeps `text` if it has the shape of an address, in place of an earlier one; drops it
   * otherwise. `now`: milliseconds of a clock that also runs while the device sleeps.
   */
  @Synchronized
  fun offer(text: String?, now: Long): Boolean {
    if (text == null || !wellFormed(text)) return false
    address = text
    since = now
    return true
  }

  /** The address received, given once, unless it is too old. */
  @Synchronized
  fun take(now: Long): String? {
    expire(now)
    val taken = address
    address = null
    return taken
  }

  /** Forgets an address older than two minutes. */
  @Synchronized
  fun expire(now: Long) {
    if (now - since !in 0 until LIFETIME_MS) address = null
  }

  private fun wellFormed(text: String): Boolean =
    text.length in (PREFIX.length + 1)..MAX_LENGTH &&
      text.startsWith(PREFIX) &&
      text.none { it.isISOControl() }
}
